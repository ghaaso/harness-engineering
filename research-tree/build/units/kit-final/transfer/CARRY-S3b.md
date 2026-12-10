# Carrying, group S3b: the source archives of published systems

Session S3b (Fable), 10 December 2026, step 3 of the kit's final-design round. Brief:
`research-tree/build/briefs/KIT-FINAL-STEP3-CARRY.md`. His words (`KIT-FINAL-DESIGN-STATE.md` lines 7 to 21;
`KIT-REDO-STATE.md`, "His words for this round") outrank the brief and this file.

**Standing. Nothing was run, built, fetched, simulated or tried.** Nothing is designed, chosen, ranked or judged. Every
size given for the kit is arithmetic on a field's law or figures and is marked [mine]; none is a result.

**The accounts carried here** (`research-tree/build/units/kit-final/accounts/`): `ACC-AR1-published.md` (28 entries:
X-094 halvade, X-093 adam, the second read in part), `ACC-AR2-published.md` (22 entries: X-095 aiida-core),
`ACC-AR3-published.md` (34 entries: X-100 coscientist, X-097 BioDiscoveryAgent, X-096 Biomni), `ACC-AR4-published.md`
(11 entries: X-098 virtual-lab, the core library only) and `ACC-AR5-published.md` (32 entries: X-101 paper-qa, X-102
aviary). 127 entries. The group has no old account. `FIELD-PUBLISHED-SYSTEMS.md` is session S5a's; it was opened here
at its entries C2 and A4 only (lines 111 to 127, 258 to 299), which two of these accounts add to.

**The two partial accounts.** The readers of `ACC-AR4` and `ACC-AR5` were stopped part-way by the platform's safety
check. What they wrote is carried; nothing in their archives was opened here. `ACC-AR4` has no entry for two of its
three systems (chemcrow, robin) and nothing from the notebooks of the first; `ACC-AR5` has no entry for its third
system (aizynthfinder), though its table announces one. Those are in list (a), part 5, under "never written".

**How each statement is known.** [account]: taken from the account, whose reader read the archive member at the lines
named; the place is the account's. [opened]: I printed the member at the lines named from the archive in this session
(`unzip -p`, nothing unpacked). [mine]: my own step, an inference or arithmetic that no text states. [record]:
`kit-redo/TRANSFER.md`, by its line numbers. Archives are under
`C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\published-systems\repos\<key>\<key>.zip`. Member
names are shortened as the accounts shorten them: for halvade `S/` is `halvade-master/halvade/src/be/ugent/intec/halvade/`,
`U/` its upload tool, `D/` its documentation; for adam `G/` is `adam-master/adam-core/src/main/scala/org/bdgenomics/adam/`
and `Doc/` is `adam-master/docs/`; for aiida-core members follow `aiida-core-main/src/aiida/`.

**The kit's side** is `TRANSFER.md` section 2: the quantities Q1 to Q14 and the relations R1 (what a worker costs), R2
(throughput follows tokens per job) and R3 (width is a rate of tokens). "The record" below is that file; "v2" is the
shipped architecture it speaks of. Block ids of other sessions (S2-, S3a-, S5b-) point into their `CARRY-*.md` files.

Parts: 1 two genome pipelines at large width, in their code (S3b-1 to S3b-17) · 2 a workflow engine with a kept
record, in its code (S3b-18 to S3b-28) · 3 agent loops, rounds, critics, meetings and hand-offs (S3b-29 to S3b-40) ·
4 parallel maps, tools side by side, environments, limits, grading and accounting (S3b-41 to S3b-56) · 5 the five
lists.

---

## Part 1. Two genome pipelines at large width, in their code (X-094 halvade, X-093 adam)

### S3b-1. The number of pieces is a fixed multiple of the slots, with a floor, and the cut is redone until it fits
- From: `ACC-AR1` AR1-3 (X-094 `S/HalvadeOptions.java` 235 to 274; `S/HalvadeResourceManager.java` 129 to 143).
- In the field: the number of second-phase tasks asked for is a fixed multiple of the second-phase slots of the
  cluster; it has a floor; the data are cut for that number, and if the cut yields more pieces than asked the target
  is lowered by 5 % and the cut made again. Law: `reduces = (int) (1.845 * nodes * reducerContainersPerNode);`
  `if (reduces < 26) { reduces = 26; // set a minimum of 26 reduces so at least all big chromosomes have one reduce
  task. }`; `while (tmpReduces > reduces) { ... tmpReduces = splitter.getRegionCount(); factoredReduces = (int)
  (factoredReduces * factor); }` with `factor = 0.95` [opened]; for the second pass of the two-pass run the factor is
  1.75 [opened]. Condition: the user may give the number instead (`nReduces`); the number of first-phase tasks is not
  computed at all, it is the number of input files (S3b-8) [account]. An earlier rule stands commented out in the same
  lines: `coverage = Math.max(1.0, DEFAULT_COVERAGE * (inputSize / DEFAULT_COVERAGE_SIZE))` and `reduces = (int)
  (coverage * REDUCE_TASKS_FACTOR)` [opened], with `REDUCE_TASKS_FACTOR = 1.68 * 15`, `DEFAULT_COVERAGE = 50`,
  `DEFAULT_COVERAGE_SIZE = 86` [account, lines 136 to 138]. Sizes: 1.845 and 1.75 pieces per slot; floor 26; step
  0.95.
- In the kit: pieces of a round against the requests the meter carries at once (p of the record's group 1, from R3).
  A rule the kit could follow: a program sets the number of pieces from p before the round and cuts for it; no model
  turn takes part.
- Law carried: n = max(F, floor(c x p)), c = 1.845; the cut is repeated with the target x 0.95 while it yields more
  than n. What becomes what: second-phase slots, requests at once; regions, pieces; the floor F, the number of natural
  units that each need a piece of their own (the code's stated reason for 26). No counterpart: nodes times containers
  (the kit has one machine and its width is a rate of tokens).
- Condition carried: met: computed by a program before any worker starts. Not known: p (it hangs on Q3), and which of
  the code's two rules fits pieces whose times vary as places' times do: by the slots (the live rule) or by the amount
  of work (the commented one).
- Size carried: [mine] p = 4 gives 7 pieces and p = 16 gives 29, so below about 14 slots the floor decides. The old
  account's count from the paper, 1,261 regions for 59 or 64 tasks at once (record lines 273 to 275; `FIELD-PUBLISHED-
  SYSTEMS.md` line 267 [opened]), is what the commented rule gives: 50 x 1.68 x 15 = 1,260. The live rule on 59 slots
  gives 1.845 x 59 = 108. The same code has held both: about 21 pieces per worker by the amount of data, and under 2
  per slot by the slots.
- Group: 1 (more pieces than slots).
- Competes with, depends on: the record's "twice the number of cores" from C1 (line 274); S2-32 (re-cutting from
  measured sizes); S3b-3 (the count-based cut runs inside the same loop). Depends on S3b-14 (the slots) and S3b-2.
- Opened: `S/HalvadeOptions.java` 235 to 274; `S/HalvadeResourceManager.java` 129 to 143.

### S3b-2. One length for every piece, from the total and the count; small units packed under one key
- From: `ACC-AR1` AR1-4 (X-094 `S/utils/ChromosomeSplitter.java` 302 to 313, 452 to 511).
- In the field: the piece length is the whole length over the wanted count. A unit at least that long is cut into
  equal parts; units shorter than it are packed one after another under one key until the packed length passes a
  fifth of a piece, then a new key begins. Law: `regionLength = (int) (genomeLength / reduceCount);` `regionsPerChr =
  (int)Math.ceil((double)seqlen / regionLength); int regionSize = (seqlen / regionsPerChr + 1);` `if(currentKeySize >
  regionLength/LT_FACTOR) { currentKey++; ...}` [opened]. Condition: used when neither load counts nor a file of
  coupled units is given [account]. Sizes: `LT_FACTOR = 5.0` [account, line 121]. The old account's "regions of 2.5
  million letters" is not a constant of the code: the length follows from the total and the count [account]. Its
  stated limit: the length cut "does not see where the data lie"; equal lengths are equal tasks only if the data are
  spread evenly [account].
- In the kit: a unit is a file or module, length is the text of the job's places in tokens, a key is a piece. A rule
  the kit could follow: piece size is the job's text over the number of pieces; a file larger than a piece is cut into
  equal parts at its own borders; small files of one area are packed into one piece until it passes a fifth of a
  piece.
- Law carried: L = T / n; a unit of size u at least L gives ceil(u / L) parts of equal size; units below L are packed
  while their sum is at most L / 5. T: tokens of all places of the job; n from S3b-1. No counterpart: the field has
  one coordinate, so "one after another" is given; files have no such order, and the packing needs one (the map's
  areas).
- Condition carried: met: a program does it from sizes alone. Broken: equal length is not equal work in code, since a
  place's work follows what has to be decided there; the field's own limit applies in full. Not known: how unevenly
  work is spread per token of code (the record's measurement 12, the spread of times per kind of place).
- Size carried: [mine, from the rule] a packed piece closes after the unit that takes it past L / 5 and each packed
  unit is below L, so packed pieces lie between 0.2 L and 1.2 L: a six-fold spread is built in. For a job of 100 K
  tokens of places and 14 pieces L is about 7 K, and packed pieces start near 1.4 K.
- Group: 1 (the cut by rule). Also 7 (the size of a piece).
- Competes with, depends on: S3b-3 and S3b-4 (the other two cuts of the same code); S2-32; the record's group 7,
  point 2 (size from a measured order). Depends on S3b-1.
- Opened: `S/utils/ChromosomeSplitter.java` 302 to 313, 460 to 495.

### S3b-3. Pieces cut by counted load, or kept as they are and handed out heaviest first
- From: `ACC-AR1` AR1-5 (X-094 `S/utils/ChromosomeSplitter.java` 142 to 151, 383 to 448, 513 to 586).
- In the field: given a file of counts per small window, pieces are cut by count: the target is the total count over
  the wanted number of pieces; windows are added to a piece until the next would pass the target; a single window
  above the target is a piece by itself; a remainder under half the target joins the previous key. Law: `int
  avgReadsPerRegion = (int) (readsPerGenome / reduceCount);` `if (region.reads > avgReadsPerRegion) {...}` own key;
  `else if(currentKeySize + region.reads > avgReadsPerRegion)` close; `if(currentKeySize < avgReadsPerRegion/2 &&
  currentKey > 0)` previous key [opened]. A second option keeps the length cut and renumbers the keys by counted load,
  largest first (`return o2.reads - o1.reads;`), and since a key goes to task `key modulo tasks` the key order is the
  order of hand-out [account]. Condition: the counts come from an earlier run; "no count is taken within the run";
  the counting option is documented as "only used for debugging purposes" [account]. Sizes: the half-target rule;
  counts "per 10k pos" [account].
- In the kit: a count per place that a program has before the round (users of a symbol in the map, lines, an earlier
  job's tokens at that place) stands for load. Two rules the kit could follow: close pieces at equal counted load; or
  keep the cut and start the heaviest pieces first.
- Law carried: A = (sum of counts) / n; close a piece when the next item would pass A; an item above A stands alone;
  a remainder below A / 2 joins the piece before. Order: pieces sorted by counted load, descending. What becomes what:
  reads per window, the count per place. No counterpart for "an earlier run of the same sample": an earlier job on
  the same code is another job.
- Condition carried: met: counts cost no tokens. Broken: the field's counts are the load itself, measured earlier; a
  count taken from the map is a stand-in. Not known: how well any such count foretells a place's time (the record's
  C11 gives its field's figure: a cheap count flags about 15 % of pieces and catches 96 to 100 % of the slow ones,
  lines 1184 to 1187 [record]).
- Size carried: none in the code beyond the half-target rule. [mine] With heaviest first, the pieces still running at
  the end of a round are the lightest ones, so the round's tail is made of its shortest pieces.
- Group: 1. Also 2 (what is started first).
- Competes with, depends on: S3b-2 (cut by length), S3b-4 (borders in gaps), S3b-15 (what the tail gets); the
  record's C11; S2-24 (order among ready work).
- Opened: `S/utils/ChromosomeSplitter.java` 383 to 448. In those lines the counter of pieces is raised only in the
  closing branch (line 429), not for a window that stands alone nor for the last piece of a unit; S3b-1's loop reads
  that counter.

### S3b-4. A border is put in the middle of a gap between coupled units
- From: `ACC-AR1` AR1-6 (X-094 `S/utils/ChromosomeSplitter.java` 315 to 381; `D/options.rst` line 31).
- In the field: given a file of the positions of coupled units, a piece is extended unit by unit while it is shorter
  than the piece length, or while the next unit starts within a set distance of its end; otherwise it is closed
  halfway into the gap and the next begins there. Law: `if ((currentEnd - currentStart) < regionLength) {extend} else
  if (start < currentEnd + MIN_GENE_SEPARATION) {extend} else { currentEnd = currentEnd + (start - currentEnd) / 2;
  ... close }`. Purpose, in the documentation: pieces that follow the units' borders "to avoid counting double".
  Condition: the file is given by the user; the last piece of a sequence runs to its end. Sizes:
  `MIN_GENE_SEPARATION = 100000` [all account].
- In the kit: a coupled unit is a function, a class, or a set of symbols the map ties together; a gap is the stretch
  between two such units. A rule the kit could follow: a border never falls inside a coupled unit; it falls halfway
  into a gap wider than a set least separation.
- Law carried: extend while (length < L) or (next.start < end + g); else border = end + (next.start - end) / 2. g: the
  least separation. No counterpart: one coordinate. In code "distance between two units" has two candidates, lines
  within a file and edges of the map, and the law is silent on which.
- Condition carried: met: units and their extents come from syntax (v2 part 1). Broken: a coupling that crosses files
  has no gap in which a border could be put. Not known: g.
- Size carried: [mine] with the default reference of 3.09 billion letters (S3b-8) and 108 pieces, L is about 29
  million and g = 100,000 is about a third of one per cent of a piece. For the kit g has to be measured.
- Group: 1 (the item that spans is avoided by the cut, where the record's devices (i) and (ii) house it or flank it).
- Competes with, depends on: S3b-6 (the border item sent to both sides); the record's C1, device (i); S3a-2 (coupling
  handled at the cut). Depends on S3b-2 for L.
- Opened: account only.

### S3b-5. The cut is computed once, before any worker starts, and every worker reads it as one small file
- From: `ACC-AR1` AR1-7 (X-094 `S/utils/ChromosomeSplitter.java` 588 to 631; `S/HalvadeOptions.java` 269 to 273),
  AR1-21 (`S/HalvadeOptions.java` 698 to 729, 926 to 967; `S/hadoop/mapreduce/HalvadeMapper.java` 72 to 86).
- In the field: the driver writes the list of pieces (the count, then for each piece its unit's name, start, end and
  key) to one file on the shared file system and puts its path in the job's configuration; every first-phase task
  reads it at start. Law: `dos.writeInt(regions.size()); for(BedRegion region : regions) { dos.writeUTF(region.contig);
  dos.writeInt(region.start); dos.writeInt(region.end); dos.writeInt(region.key); }`. All external programs travel the
  same way, as one archive in each job's cache that each task finds by name; arguments can be added to any of 22
  named tool calls, and an unknown name stops the run. A dry run computes the task sizes and the pieces and returns
  before any job (AR1-1). Sizes: 22 tool names [all account].
- In the kit: the cut is a file a program makes before the round (rows of v2's ledger); a worker's start reads its
  row. A rule the kit could follow: one author of the cut; workers read it and never derive it; a dry run prints the
  cut and the sizes with no request sent.
- Law carried: no law in numbers. The form: one list, four fields a row, written once, read by all. What becomes what:
  the job's configuration, the work order of a request; the cached archive of programs, the tools every worker has.
- Condition carried: met in full; nothing in it hangs on the platform.
- Size carried: [mine] a list of n pieces is n rows of four fields, some tens of tokens a row; at n = 108 a few
  thousand tokens, read once per worker only if each is sent the whole list and not its own row.
- Group: 1 (point 4: the list of work read once). Also new: the job's description kept apart from its running.
- Competes with, depends on: S2-40; S2-6 (the unit sees only declared, unchanging inputs). Depends on S3b-2 to S3b-4.
- Opened: account only.

### S3b-6. A border item goes to every piece it touches; the duplicates are settled afterwards by a rule
- From: `ACC-AR1` AR1-8 (X-094 `S/utils/ChromosomeSplitter.java` 166 to 251; `S/tools/AlignerInstance.java` 108 to
  172), AR1-18 (`S/hadoop/mapreduce/HalvadeReducer.java` 69 to 126; `VCFCombineReducer.java` 40 to 110;
  `S/MapReduceRunner.java` 241 to 273), AR1-23 (X-093 `G/ds/GenomicDataset.scala` 755 to 917; `G/ds/GenomeBins.scala`
  31 to 75; `Doc/api/pipes.rst` 1 to 161).
- In the field: two forms. (a) Duplicate, then keep the best. Each record is looked up by up to four positions, the
  set of piece keys is made unique, and the record is written once per key; one position is an estimate (`// is
  approximation, but is best we can currently do!`); `for(Integer key : keys) { ... context.write(writableRegion,
  writableRecord); count++; }` [opened]. At the join one task reads all results keyed by position and writes, at one
  position, only the record with the highest score: `if(bestVar.get().getPhredScaledQual() <
  tmpVar.get().getPhredScaledQual()) bestVar = tmpVar;` [opened]; a piece uploads a result only if it holds something
  [account]. (b) Flank, then trim. Each record, widened by a flank, is keyed to every equal-length bin it touches:
  `val regions = getReferenceRegions(r).map(_.pad(flankSize))`, `(bins.getStartBin(rr) to bins.getEndBin(rr)).map(b =>
  (rr, b))`; after the external program has run, "discard all items that fall outside of their own partition's region
  bound": `regions.exists(_.overlaps(region))` [opened]. Conditions: (a) holds for records with both ends on one
  sequence unless the user keeps the others; the user may ask for every record at a position; its stated loss is
  "two different findings at the same position are reduced to one by score alone", and the header comes from one file
  [account]. (b) holds for aligned data; the flank is the caller's [opened]. Sizes: up to four positions; flank
  default 0 [opened]; one joining task. The paper behind (a): such doubles "are rarely observed" and 99 % of findings
  equal the sequential run's (`FIELD-PUBLISHED-SYSTEMS.md` lines 269 to 271, 290 [opened]).
- In the kit: a border item is a stretch of text that two pieces both read, or both may change. Two rules the kit
  could follow: (a) both pieces get it and both may report on it, and at landing a program keeps one finding per
  position by a fixed rule; (b) both pieces get it as flank, and each piece's output is cut back by a program to the
  piece's own stretch.
- Law carried: (a) keys(item) = the set of pieces its positions touch; join: per position keep the maximum by score.
  (b) keep an output x only if x overlaps own(piece). What becomes what: position, a place and its line range; own
  stretch, the piece's range of the cut. No counterpart for the score unless a check gives one.
- Condition carried: (b) is met: a program can cut a list of edits back to a range. (a) is broken in one respect: the
  field's doubles are one finding made twice, while two workers' edits of the same lines are two different findings,
  and the field itself names "by score alone" as a loss. Not known: how many items touch two pieces at a given cut
  (the record's measurement 15).
- Size carried: none for the kit. The cost of sending an item to both sides is its tokens times the pieces it
  touches, two for nearly all [mine].
- Group: 1 (margins; items that span).
- Competes with, depends on: the record's C1, device (i) (items that span housed in a piece of their own) and device
  (ii) (a read-only margin, a double assigned by position alone), lines 266 to 272; S3b-4; S3a-7 (the neighbour's
  finished change as a description); the record's section 5, row 6. Depends on S3b-7.
- Opened: `S/utils/ChromosomeSplitter.java` 229 to 241; `S/tools/AlignerInstance.java` 108 to 134;
  `S/hadoop/mapreduce/VCFCombineReducer.java` 55 to 72; `G/ds/GenomicDataset.scala` 786 to 835, 893 to 917.

### S3b-7. The framework partitions, sorts and groups: one call gets all items of one piece, in order; keys by index fail when two lists are numbered differently
- From: `ACC-AR1` AR1-9 (X-094 `S/hadoop/partitioners/`; `S/hadoop/datatypes/ChromosomeRegion.java` 29 to 96;
  `S/MapReduceRunner.java` 206 to 231), AR1-22 (`D/troubleshooting.rst` 15 to 25).
- In the field: the key of a first-phase output carries the unit's index, the position and the piece key. The
  partitioner sends it to task `key modulo tasks`; the sort orders by piece key, then unit, then position; the
  grouping compares the piece key only, so one call receives all records of one piece in order, and the tools' own
  sorting is replaced. Law: `return key.getReduceNumber() % numReduceTasks;` and the comparators quoted in the
  account. Sizes: a key of three 4-byte integers. The documented failure: records are assigned "by index in the
  sequence dictionary ... and this causes wrong matching between steps" when an input lists the units in another
  order than the reference; a later step then runs so slowly that it "seems stuck"; the code holds no check of the
  two orders [all account].
- In the kit: the dispatcher (a program) gathers everything that belongs to a piece and sends it as one request,
  ordered; a worker neither sorts nor searches for its items. A second rule the kit could follow: an item is known by
  a name or a key made from content, or the two orders are compared before the run.
- Law carried: task = key mod n; order (piece, unit, position). In the kit the modulo has no use where workers pull
  from one queue. The failure carries as it stands: the kit's lists (the map, the ledger, the checks) are made by
  different programs at different times, and an index into one is not an index into another.
- Condition carried: met for the grouping. The failure's condition (two numberings of one set) is one the kit can
  meet whenever a list is rebuilt between rounds. Not known: nothing here.
- Size carried: none.
- Group: 1 (point 4). Also 8 (identity in the record).
- Competes with, depends on: S2-36 (ids made from content); S5b-4 (an order nobody wrote down). S3b-6 depends on it.
- Opened: account only.

### S3b-8. The size of an input piece is fixed beforehand by a limit; one unsplittable piece is one task; a coupled pair is never cut
- From: `ACC-AR1` AR1-10 (X-094 `U/HalvadeUploader.java` 149 to 244, 335 to 386; `U/BaseInterleaveFiles.java` 30 to
  115; `U/input/PairedFastQReader.java` 37 to 60; `S/hadoop/mapreduce/HalvadeTextInputFormat.java` 17 to 24).
- In the field: a tool run before the job writes the input as compressed parts and starts a new part when the size
  passes a limit: `private int bestFileSize = 60000000; // <64MB`; `if(tSize > maxFileSize) { writeData(...); part++;
  ...}`. A pair is never divided: a block that cannot take both members is closed, and a pair cut short is undone to
  the last checkpoint (`block.revertToCheckPoint()`). The job declares its input files not splittable, so each part
  is exactly one first-phase task. Condition: the size is tested after each block, so a part may pass the limit by up
  to one block. Sizes: 60,000,000 bytes, changeable; a block of 50,000 lines, "~ only 3MB unzipped -> more accurate
  file sizes"; a bounded queue of 10 blocks per writer thread; default reference size 3,088,286,401 and item length
  151 [all account]. The law of piece size from the paper is in the record (lines 275 to 277): few large pieces
  balance badly, many small ones pay set-up, and the best size was found "after extensive testing" [record].
- In the kit: the piece handed to one request is made beforehand at a set size; text that belongs together (a
  function and its test, a declaration and its definition) closes the piece early instead of being cut. A rule the
  kit could follow: pieces are cut by a program at a size limit, with the overshoot bounded by one unit.
- Law carried: close a piece when its size passes S; on a coupled unit that does not fit, go back to the last unit
  border. S: the field's came from testing and from the size of one storage block. In the kit S has two bounds that
  other mechanisms give: what one request does right (the record's group 7, point 2) and the set-up paid per piece
  (S2-32).
- Condition carried: met: a program cuts and the overshoot is bounded. Not known: S.
- Size carried: the field's 60 MB is its own. [mine] The overshoot is at most one block, under 5 % of a part.
- Group: 1 (the size of a piece). Also 7 (point 2).
- Competes with, depends on: S2-32; the record's lines 275 to 281 (the optimum of piece size; the rule of thumb of
  C12). S3b-1 depends on it for the first phase's count.
- Opened: account only.

### S3b-9. An unmodified program wrapped by the task as a stream, with counters on both sides of the wrapper
- From: `ACC-AR1` AR1-11 (X-094 `S/tools/BWAMemInstance.java` 32 to 123; `S/tools/AlignerInstance.java` 67 to 106;
  `S/utils/SAMStreamHandler.java` 37 to 111), AR1-20 (`S/hadoop/mapreduce/HalvadeCounters.java` 23 to 69).
- In the field: each first-phase task starts one instance of the external program; every input line is written to
  its standard input; a second thread reads its output, parses each line into a record and writes it on under its
  piece keys; at the end the input is closed, the task waits for the program and joins the reader. Law: writing to an
  instance that is not running raises (`if (proc.getState() != 1) { ... throw new IOException(...)`) [opened]; a
  non-zero exit raises; the program's output has to be drained while it is fed, "otherwise the process blocks"
  [account]. Counters, summed by the framework over all tasks: input items, records sent on, unaligned records, pairs
  on different units, wall time per tool, bytes of deleted temporary files: 24 of time, 2 of input, 5 of output, 5 of
  file size [account]. Its holes, as the account states them: an exception in the reading thread "is logged and the
  thread ends" and does not fail the task by itself; the parser is lenient and goes on "even if bad line"; the thread
  that would report liveness around tool calls is commented out [account].
- In the kit: the model request is the program that cannot be changed; the harness feeds it and reads it. A rule the
  kit could follow: the harness, not the worker, turns a reply into keyed records; per piece it counts what went in,
  what came out and what was dropped, and the counts are summed over the round; a reader that fails fails the unit.
- Law carried: [mine, from the counters the field keeps] conservation per piece: items in = records out + counted
  drops. The field keeps the counters and does not state the equation as a check.
- Condition carried: met: the harness parses every reply. The field's hole carries as a warning: a lenient reader
  that skips what it cannot parse loses work silently unless the counts are compared.
- Size carried: none.
- Group: new: measuring the result. Also 8 (point 4).
- Competes with, depends on: S5b-3 (a manager laid over tools not built for it); S3b-56 (accounting); S3b-10 (what a
  failure then does).
- Opened: `S/tools/AlignerInstance.java` 98 to 106.

### S3b-10. A failed attempt is run again by the framework, and the later attempt takes the path with the smaller peak need
- From: `ACC-AR1` AR1-12 (X-094 `S/hadoop/mapreduce/GATKReducer.java` 63 to 114; `DnaGATKReducer.java` 28 to 81;
  `S/tools/GATKTools.java` 467 to 483; `D/hadoop.rst` 136 to 143).
- In the field: every external program is waited for, and a non-zero exit raises an exception that fails the task
  attempt; the framework starts a new attempt. The task reads its attempt number and chooses its method by it: `isFirstAttempt =
  taskId.endsWith("_0");` `if(useElPrep && isFirstAttempt) elPrepPreprocess(...); else { if(!isFirstAttempt)
  Logger.DEBUG("attempt " + taskId + ", preprocessing with Picard for smaller peak memory"); ...
  PicardPreprocess(...); }` [opened]. Condition: second phase only; the switch is by attempt number, not by the cause
  of the failure; the number of attempts is the framework's and the code sets none (a constant `RETRIES = 3` is
  declared and used nowhere) [account]. Sizes: the fast method's container is 16 GB against 6 GB without it (S3b-14);
  the documentation sets the task's time limit to 30 minutes because "the execution time can vary to a certain
  degree" [account].
- In the kit: a place whose first attempt ended for want of a resource (the window filled, the reply was cut at its
  length limit, the time ran out) is made again by a path that needs less of that resource, not by the same request
  once more. A rule the kit could follow: the dispatcher passes the attempt number, and attempt two and later take the
  lighter path.
- Law carried: attempt 0 takes the fast path with peak need M1; every later attempt the slow path with M2 < M1. What
  becomes what: peak memory, the largest window (or the longest reply) the attempt needs. No counterpart: the field's
  two paths give the same result; a smaller piece or a shorter prefix in the kit may not.
- Condition carried: met: the ledger knows the attempt (v2's generations). Broken: sameness of result between the two
  paths. Not known: which share of the kit's failures are failures of a resource.
- Size carried: M1 / M2 = 16 / 6 = 2.7 [mine]. Nothing for the kit until failures are counted by kind.
- Group: 7 (the way back). Also 2 (the second start) and 4 (attempts made different on purpose).
- Competes with, depends on: S2-31 (resources raised at a retry: the opposite direction); S2-30 (the retry ladder);
  S3b-27 (a restart only where a handler knows the failure); S3b-42; the record's section 5, row 4.
- Opened: `S/hadoop/mapreduce/DnaGATKReducer.java` 38 to 56; `GATKReducer.java` 76 to 114. In the first, the same
  branch also sets six threads whenever the tail option is on, whatever the attempt (S3b-15).

### S3b-11. A large shared input is fetched once per node under a lock and checked before reuse; loaded once into shared memory, with a file that says which one is loaded
- From: `ACC-AR1` AR1-13 (X-094 `S/utils/HalvadeFileLock.java` 21 to 78; `S/utils/HalvadeFileUtils.java` 62 to 401),
  AR1-14 (`S/hadoop/mapreduce/StarAlignPassXMapper.java` 25 to 109; `D/hadoop.rst` 214 to 226).
- In the field: every task needs the reference files locally. A task takes the node's lock, copies a file only if it
  is absent, and if present checks it and fetches it again on a failed check: `lock.getLock(); if(!f.exists()) {
  fs.copyToLocalFile(...); } else { ... if(!checkCrc(lfs, to)) { f.delete(); ... fs.copyToLocalFile(fromPath, toPath);
  } }` [opened]; other tasks wait, polling the lock every second [account]. For one aligner the first task on a node
  loads the index into shared memory and writes into the lock file which pass's index it is; a later task reads the
  value, and if it is the other one, unloads it and loads the right one [account]. Conditions: before the job the
  driver checks that every required file exists and stops with the list of those missing; a job ended before its time
  can leave the locks so that the fetch "does not happen correctly", the remedy being to delete them; the test for
  "last task, unload" compares the task's number with the total and "does not see whether other tasks on the node
  still run"; the cluster's own memory check has to be off, since it counts the shared memory against each task
  [account]. Sizes: a task's container is 6 GB with the shared index against 32 GB with a private one; poll 1,000 ms;
  a full check of one large file "52m 16s" by the code's comment [account].
- In the kit: the shared input is the prefix; shared memory is the cache; the lock file's value is which prefix is
  live. A rule the kit could follow: the first worker of an area writes the prefix; each later one confirms from its
  reply's usage figures that it read it; a prefix of another generation is replaced and never mixed.
- Law carried: take the lock; if absent, fetch; if present, verify, and on failure delete and fetch again. Need per
  worker falls from the private copy to the shared one. No counterpart: the cache offers no lock a worker can take,
  so two first requests at once both write (S3b-24 holds the field's remedy for that); shared memory stays until
  unloaded, while the cache entry lapses 5 minutes after its last hit (Q4).
- Condition carried: met: one machine, one directory (Q4). Broken: the lock. Not known: Q5 (whether a request reads
  what another wrote), and Q3.
- Size carried: [mine] on the documentation's node of 128 GB and 24 cores (S3b-14): 128 / 32 = 4 tasks with a private
  copy and min(24, 128 / 6) = 21 with the shared one, five times the workers on one node. In the kit, by R3, width
  rises by (P + d) / (cP + d) for a prefix P, own text d and a cached read weighing c of a fresh one: 5.5 at P = 20 K,
  d = 2 K, c = 0.1, and 1 at c = 1.
- Group: 2 (state set up once and shared). Also 6 (1 (a), text already paid for).
- Competes with, depends on: S2-10; S5b-38 (the platform holds helpers until one has written the prefix); S3b-24;
  S3b-17. Depends on Q3, Q4, Q5.
- Opened: `S/utils/HalvadeFileUtils.java` 94 to 112.

### S3b-12. A run is a chain of whole jobs, each a barrier with a finished-mark; a first pass whose findings from all tasks are joined in one task and rebuild the shared input of the second pass
- From: `ACC-AR1` AR1-1 (X-094 `S/MapReduceRunner.java` 63 to 103, 137 to 167, 275 to 285), AR1-15
  (`S/MapReduceRunner.java` 110 to 168; `S/hadoop/mapreduce/RebuildStarGenomeReducer.java` 45 to 165).
- In the field: the driver runs one cluster job after another and waits for each; a failed job ends the run; a job
  refuses to start if its output exists. In the two-pass form every first-pass task does its part and emits what it
  found that the whole needs; one task receives all of it, writes it to one file, rebuilds the shared index with it
  and uploads it; the second pass is the normal job over the new index. Law: `pass1Job.setNumReduceTasks(1);` and the
  skip `skipPass1 = outFs.exists(new Path(tmpOutDir + "/_SUCCESS"));` Conditions: only the first pass has a mark that
  lets it be skipped; "no restart inside the main job is coded". Sizes: one joining task, given half a node's cores
  [all account].
- In the kit: round one: every worker reports what it met that all need (a name, a join, a convention); one task
  joins the reports and rebuilds the shared prefix; round two works over it. A finished round leaves a mark, and a
  re-run skips it.
- Law carried: n tasks, then 1 task, then the shared input rebuilt, then n tasks. The serial share of the run holds
  the one task and one rebuild. Skip rule: a pass whose mark exists is not run again. What becomes what: the index,
  the shared prefix; the mark, a row of the ledger.
- Condition carried: met in form: the record's group 2, point 5 (work found during a round waits for the next) is
  this arrangement. Broken: in the field the first pass does the same work as the second and its findings are of one
  known kind. Not known: whether a first pass over code finds what all pieces need, and what it costs against a
  piece of spanning items done first.
- Size carried: none stated for time. [mine] In the kit the first pass costs one more request per piece and one
  rewrite of the prefix (one cache write).
- Group: 1 (device (iii): a figure for the whole job built in parts, merged, applied in parallel). Also 2 (point 5)
  and 8.
- Competes with, depends on: the record's C1, device (i); S5b-6; S3a-31 (planning in rounds); the record's section 5,
  row 3. Depends on S3b-11 (the prefix is replaced, not mixed).
- Opened: account only.

### S3b-13. Inside a piece the tools are told to work only where the data lie
- From: `ACC-AR1` AR1-16 (X-094 `S/utils/SAMRecordIterator.java` 20 to 113; `S/hadoop/mapreduce/GATKReducer.java` 119
  to 365; `DnaGATKReducer.java` 25 to 83).
- In the field: the task walks its piece's sorted records once and builds, as they pass, the list of covered
  stretches: a record that starts within a set distance of the current stretch's end extends it, otherwise the
  stretch is closed. The list is given to every later tool of the task as the only place to work; if nothing is left
  after an optional filter the task produces nothing. Law: `if(... sam.getAlignmentStart() <= currentEnd +
  INTERVAL_OVERLAP){ extend } else { r.addRange(...); start new }`; `if(region == null) return;`. Conditions: a second
  list can be cut to the stretches, widened, which the documentation says "can improve performance in some cases but
  typically the overhead of converting is too big". Sizes: `INTERVAL_OVERLAP = 51`; `BED_OVERLAP = 301` [all account].
- In the kit: within a piece, the text a request is given is narrowed to the stretches that hold the job's items,
  two stretches being merged when closer than a gap; a piece with nothing in it is not run. A rule the kit could
  follow: the narrowing is made by a program in one pass over the piece's items.
- Law carried: extend if next.start <= end + g, else close; empty list, no run. g: the merging gap. No counterpart:
  the field's tools need nothing outside a stretch by their own law; a change in code can need a line outside it
  (the record's limit for group 1 and group 9 (a)).
- Condition carried: met: the items' positions are known before the request. Broken: sufficiency of the stretch.
  Not known: g, and the share of reads outside what was given (the record's measurement 14).
- Size carried: [mine] g = 51 is a third of the field's item length of 151 (S3b-8), and the widening of 301 is two
  item lengths.
- Group: 9 (a) (what a worker is given to see). Also 6.
- Competes with, depends on: S5b-25 (narrowing before the work); S3b-41; S3b-45; the record's opening rule of 9 (a).
- Opened: account only.

### S3b-14. Workers per machine from a fixed table of needs per kind of job: the smaller of two capacities over two needs
- From: `ACC-AR1` AR1-2 (X-094 `S/HalvadeResourceManager.java` 28 to 127; `D/hadoop.rst` 146 to 173).
- In the field: each kind of job has a memory need for a first-phase and a second-phase container, held in a table.
  Containers per node are the smaller of the cores and the memory over the need, at least one; threads per container
  are the cores over the containers. Law: `opt.mapContainersPerNode = Math.min(tmpvcores, Math.max(tmpmem / mmem,1));`
  `opt.mthreads = Math.max(1, tmpvcores/opt.mapContainersPerNode);` `opt.maps =
  Math.max(1,opt.nodes*opt.mapContainersPerNode);`; a need above the node's memory stops the job ("Not enough memory
  available on system"); the second phase starts only when the first is nearly done: `"mapreduce.job.reduce.slowstart
  .completedmaps", "0.99"` [opened]. Conditions: the user may override needs and counts; "the table is fixed per job
  type; the code does not measure a task's real memory" [account]. Sizes: needs of 2, 4, 6, 10, 16 and 32 GB by kind
  of job [account]; the task's own process gets 40 % of its container, 80 % in the joining job, the rest left to the
  programs it starts [opened]; the documentation's node has 128 GB and 24 cores [account].
- In the kit: this is R3 with two resources. A rule the kit could follow: workers at once = the smaller of the count
  the platform starts (Q1) and the meter's rate over the spend rate of that kind of worker, from a table of spend
  per kind of worker fixed before the run.
- Law carried: w = max(1, min(C1 / n1, C2 / n2)). C1: cores, the platform's count; C2: memory, tokens a minute the
  window sustains; n1, n2: the kind of worker's need of each. The hold on the second phase carries as: checks and
  landing are not started in force until nearly all writing of the round is done.
- Condition carried: met: both capacities are numbers a program can hold. Broken, as in the field: the table is not
  measured; for coding workers the spend per worker is not known (Q6, Q7).
- Size carried: the record's own figures give about four (0.17 M a minute over 45 K a minute, lines 316 to 319)
  [record]. The field adds the form of the table and nothing to the number.
- Group: 5 (point 3, the rate set at the limiting resource). Also new: how the kit's sizes are computed.
- Competes with, depends on: S2-20 (named resources with limits); S2-31 (needs learned from the first tasks); the
  record's section 5, row 9 (sizes recomputed or held constant). S3b-1 depends on it.
- Opened: `S/HalvadeResourceManager.java` 70 to 120.

### S3b-15. At the tail, when fewer tasks remain than slots, the last tasks take the idle capacity
- From: `ACC-AR1` AR1-19 (X-094 `S/tools/AlignerInstance.java` 94 to 96; `S/hadoop/mapreduce/GATKReducer.java` 105 to
  114; `DnaGATKReducer.java` 41 to 52; `D/options.rst` line 51).
- In the field: a task computes how many tasks remain after it; if fewer remain than there are containers it raises
  its threads. Law: `if(tasksLeft < containers ) threads = Math.max(6, threads);` and, in the second phase,
  `tasksLeft = Integer.parseInt(context.getConfiguration().get("mapred.map.tasks")) - taskNr; if (redistribute &&
  tasksLeft < containers) { threads = 6; }` [opened]. Conditions: off unless asked for; "Only use when the cores per
  container is less than 4" [account]. Its limits as the account states them: the second-phase test sets the number
  of first-phase tasks against the task's own second-phase number; the container's size is not changed, so the extra
  threads use cores the scheduler counts as given to others [account; the first seen in the lines opened]. Sizes: 6
  threads.
- In the kit: when the places left are fewer than the slots, the free slots go to the places still in work. One
  request cannot use a second slot; its counterpart is a further variant or a second start of a remaining place (the
  record's groups 2 and 4).
- Law carried: if left < slots then share per task = max(6, share). In the kit: starts per remaining place =
  floor(slots / left) [mine].
- Condition carried: met for the count of slots. Broken for the capacity: in the kit the capacity is the meter, and a
  free slot is not free tokens (R3); the field's own flaw has the same form (the threads were never the task's).
  Not known: Q3.
- Size carried: 6 threads, where the paper's instances have 6 or 8 (record line 279) [record]. None for the kit.
- Group: 2 (what free capacity is given to). Also 4 and 5.
- Competes with, depends on: the record's group 2, point 4 (a second start fired by the lap of time, with no rule
  about idle slots); v2's rule 11; S2-11; S3b-3 (with heaviest first the tail is the light pieces).
- Opened: `S/tools/AlignerInstance.java` 94 to 96; `S/hadoop/mapreduce/GATKReducer.java` 105 to 114.

### S3b-16. The bounds of each piece are stored with the sorted data, and a second dataset is cut to those bounds; the join is then local
- From: `ACC-AR1` AR1-25 (X-093 `G/ds/GenomicDataset.scala` 560 to 753, 2,907 to 3,066), AR1-26
  (`G/ds/ShuffleRegionJoin.scala` 35 to 109, 339 to 493; `Doc/algorithms/joins.rst`; `Doc/api/joins.rst`).
- In the field: a sort can store, per partition, its first item and its furthest-reaching item ("this includes any
  extremely long regions"). A second dataset is then cut to these bounds, each item (widened by a flank) going to
  every partition whose span it overlaps: `regionsWithIndices.dropWhile(!_._1.overlaps(paddedRegion))
  .takeWhile(_._1.overlaps(paddedRegion))`; "It will assign a record to multiple partitions if necessary" [opened].
  The two sides are zipped partition by partition and merged locally with a sliding cache of the second side
  [account]. An even cut of a sorted dataset numbers all items and sends item i to partition floor(i / average),
  never more partitions than items [opened]. Conditions: the first side has to be sorted with its bounds stored
  ("Cannot copartition with an unsorted genomic dataset!"); the note on use: "best used under the condition that
  (repeatedly) repartitioning is more expensive than calculating the proper location of the records" [opened]; an
  item that maps to more than one place cannot be sorted [account]. What it replaces: equal bins, which "can never
  resolve extremely skewed data"; the kept sort and bounds make later joins "much faster because the data are
  already relatively balanced and sorted" [opened]. Sizes: the documentation's "10–100x" for the balancing step
  and the code's note of "roughly 25%" for trimming the cache in place [account; neither opened].
- In the kit: the cut of the code is kept as a table (piece, its range), and every other list about the code (tests,
  checks, the map's references, earlier findings) is cut to the same bounds, an item on a border going to every
  piece it touches. A rule the kit could follow: a worker receives its piece together with the tests and references
  that fall in it, and nothing has to be searched for at run time.
- Law carried: store (first, furthest-reaching) per piece; send an item to every piece whose span overlaps the item
  with its flank; join inside the piece. What becomes what: the second dataset, any list keyed by position in the
  code. No counterpart: one coordinate along which "furthest-reaching" is defined.
- Condition carried: met: a piece's range is known from the cut. Broken: the field's exclusion of items that map to
  more than one place is the kit's common case for a name used in many files, and the record's limit (one far line
  can matter wholly) stands. Not known: the share of such items.
- Size carried: none; the field's figures are its own and were not opened.
- Group: 1 (the cut reused). Also 9 (a).
- Competes with, depends on: S3b-17 (the small side sent to all instead); S3b-6; S2-29 (work goes where its inputs
  are).
- Opened: `G/ds/GenomicDataset.scala` 578 to 596, 2,907 to 2,930, 3,020 to 3,066; `Doc/algorithms/joins.rst` 1 to
  30; `Doc/api/joins.rst` 15 to 30.

### S3b-17. The small side is sent whole to every worker and the large side is left where it is; the sending is a serial step
- From: `ACC-AR1` AR1-27 (X-093 `G/ds/TreeRegionJoin.scala` 26 to 131; `Doc/api/joins.rst` 1 to 110, 186 to 240;
  `Doc/benchmarks/algorithms.rst` 16 to 21), AR1-28 (`Doc/algorithms/reads.rst`, `dm.rst`, `ri.rst`, `bqsr.rst`;
  `Doc/benchmarks/algorithms.rst`, `storage.rst`).
- In the field: one side of a join is collected into one sorted array, sent to every worker, and each partition of
  the other side looks its items up in it; nothing is regrouped. Law of use, from the documentation: the first form
  (S3b-16) "should be used if the right dataset is too large to send to all nodes and both datasets have high
  cardinality"; this one "when the right side of your join is small enough to be collected and broadcast out, and
  the larger side of the join is unsorted and the data are too large to be worth shuffling, the data are
  sufficiently skewed that it is hard to load balance, or you can tolerate unsorted output" [opened]. Its price:
  "most of the algorithms in ADAM scale linearly as the amount of compute resources is increased. The significant
  exception is BQSR ... The broadcast introduces a serial step that runs for several minutes, as the multiple
  gigabyte mask table is broadcast to all of the nodes" [opened]. Conditions: joins that keep the sent side's order
  or its unmatched items are not offered [account]. From AR1-28, the stages as documented: one stage gathers
  observations per item, sums them into one table and applies it in a second pass (S5b-6 carries it from the
  thesis); one folds overlapping targets into maximal hulls by a merge of sorted sets, and items with no target go
  to a "null" target at random and are not processed (S5b-7); one groups items and keeps the highest-scoring of each
  group, and a variant fed input already grouped "eliminate[s] the first shuffle" [account]. Sizes: strong scaling
  measured from 1 to 32 executors of 32 threads and 200 GB each [opened]; "several minutes" for a table of several
  gigabytes.
- In the kit: what every piece needs and is small goes whole into the shared prefix; the large side (the code) is
  not regrouped for it. The write of that prefix is a step that every worker waits for. A rule the kit could follow:
  the documentation's rule of use, read with "small enough to send to all" as "small enough for the root of the
  prefix".
- Law carried: T(p) = t_send + t_work / p, so the share s of the record's group 1 holds t_send, and it grows with
  the size of what is sent. What becomes what: the broadcast, the write of the root prefix to the cache; the nodes,
  the requests that read it. A second rule from AR1-28: where the input already comes grouped the way a stage needs,
  the stage's regrouping is left out.
- Condition carried: met: the root prefix is written once and read by all (if Q5 holds). Different: the field pays
  the sending once per run; the kit pays it again whenever the entry has lapsed (Q4). Not known: Q5; the time of one
  cache write.
- Size carried: none for the kit. S5b-38 found the platform's own figure for one way of starting helpers: they are
  held until the first one's response has begun, for at most 5,000 ms.
- Group: 6 (1 (a), the order of text by sharing). Also 1 (s is engineered).
- Competes with, depends on: S3b-16; S3b-11; S5b-5 (a shared fact copied into every record); S5b-6, S5b-7. The
  comparisons with another toolkit in AR1-28 (1.4 and 1.1 times) and its storage shares are not carried: list (b).
- Opened: `Doc/api/joins.rst` 15 to 30; `Doc/benchmarks/algorithms.rst` 7 to 25.

---

## Part 2. A workflow engine with a kept record, in its code (X-095 aiida-core)

The two papers on this system are carried by S5b (S5b-10 to S5b-16) and its place among laboratory job software by S2.
The blocks below carry what the code adds: the order of acts, the defaults, and three places where the code differs
from the papers (S3b-19, S3b-21, S3b-26).

### S3b-18. Submitting writes the first checkpoint and then sends only an id; the worker rebuilds the work from the record
- From: `ACC-AR2` AR2-1 (X-095 `engine/daemon/worker.py` 24 to 88; `engine/runners.py` 63 to 98), AR2-2
  (`engine/runners.py` 176 to 215; `engine/processes/process.py` 284 to 308).
- In the field: to submit, the runner makes the process (which stores its record), saves a checkpoint, closes the
  instance in memory and sends `continue_process(pid, nowait=False, no_reply=True)`; the worker that receives the
  task rebuilds the process from the checkpoint. Law: none in numbers; an order of acts. The first checkpoint is the
  only one whose failure is fatal, since "The daemon loads a submitted process from that checkpoint". Conditions:
  what cannot be sent is refused before its record is stored, "so a rejected submit must fail beforehand"; a runner
  that submits through the broker has to have a persister (`assert not (broker_submit and persister is None)`). A
  worker is one runner on one event loop; on a stop signal it cancels every task on the loop. Sizes: one worker by
  default; a recursion limit of 3,000 set in each worker [all account].
- In the kit: a work order is an id; everything a worker needs is in the record before the order is sent. A rule the
  kit could follow: store the place's row, write its first state, and only then put its id on the queue; an order
  that will be refused is refused before anything is stored.
- Law carried: record, then first checkpoint (fatal if it fails), then the id. What becomes what: the process node,
  the ledger's row of a place; the checkpoint, the place's stored state. No counterpart at one border: a model cannot
  load by id, so between the worker process and the model the text itself travels; "only the id" holds between the
  dispatcher and the worker process [mine].
- Condition carried: met by v2's D92 (the worker holds nothing). Not known: nothing here.
- Size carried: none.
- Group: 8.
- Competes with, depends on: S2-7 (the central channel carries references, not values); S5b-10 (the record is written
  first); S3a-19. S3b-19 and S3b-20 depend on it.
- Opened: account only.

### S3b-19. A task queue with slots per worker: a task stays unacknowledged until its whole outcome exists, and a lost worker's tasks go back
- From: `ACC-AR2` AR2-3 (X-095 `brokers/rabbitmq/tasks.py` 48 to 277, 286 to 407; `brokers/rabbitmq/defaults.py` 16 to
  35), AR2-5 (`brokers/zeromq/queue.py` 23 to 272), AR2-6 (`brokers/zeromq/server.py` 35 to 48, 288 to 376, 495 to
  649).
- In the field: task messages are persistent. A worker declares how many unacknowledged tasks it may hold, and is
  handed tasks only below that: "a worker declares a prefetch count when it subscribes and is only handed further
  tasks while its dispatched-but-unacknowledged count stays below it" (`return self._worker_load.get(identity, 0) <
  prefetch`) [opened]. A task's outcome is a future, and the message is acknowledged only when that outcome is done
  ("Rely on the done callback to signal the end of processing") [opened]; for a process task the outcome is the
  whole run, so one slot is held for the life of the process [account]. A cancelled outcome is requeued, "so it is
  not left unacknowledged (which would consume a prefetch slot and leave the sender hanging)"; a message that cannot
  be decoded is dropped [account]. Law: states pending, processing, finished, requeued; requeue only from the first
  two [opened]. The same queue without a broker product: each task one file `{timestamp}_{task_id}.json`; a folder of
  pending and a folder of processing; a push writes a temporary file and renames it; a pop moves the file; an
  acknowledgement deletes it; a refusal puts it at the front; and on start "Processing tasks are moved back to
  pending (crash recovery)" [opened]. Its server answers the sender as soon as the task is stored; finds a dead
  worker by heartbeat and by probing every worker that holds tasks; requeues that worker's tasks; refuses an
  acknowledgement from a worker that does not own the task [account]. Sizes: 200 slots per worker by default; a task
  leaves the queue after 7 days; connection heartbeat 600 s in the one broker (the papers' "two consecutive missed
  heartbeats" is the broker's rule; the code sets only the interval); heartbeat 2.0 s and timeout 6.0 s in the
  other; file names carry microseconds "for uniqueness" [account; the last opened].
- In the kit: the queue is the ledger's rows of places; a worker's slots are the places one dispatcher process drives
  at once; a place is "in processing" until its result has landed. A rule the kit could follow: two folders and a
  rename; a place whose holder is gone goes back to the front of pending by a program's act at start and on a missed
  heartbeat.
- Law carried: hand out while load(worker) < slots(worker); acknowledge at the outcome and not at the hand-out; on
  loss, processing returns to pending. What becomes what: prefetch, the bound on places in work per dispatcher (the
  record's group 7, point 5 fixes one such flow). The file form needs one atomic act, the rename (as the record has
  it of C3's code, line 1158).
- Condition carried: met: v2's claims, leases and generations are this (record section 7, row 5). Its price is
  delivery more than once: a task requeued after its worker had in fact finished comes a second time, and S3b-20 is
  what absorbs that. Not known: nothing here.
- Size carried: [mine] a lost holder is noticed after 6 s in the one broker and on a 600 s beat in the other; the
  record's figure from C3 is 300 s of silence. In the kit a one-request worker that is lost is known by its
  process's exit or by its time limit (S3b-47), so a heartbeat is needed only towards a held session.
- Group: 5 (the dispatcher). Also 8 and 10 (how one item is taken by one worker).
- Competes with, depends on: S2-34 (a lost worker's task returns to the queue); S5b-35 (a file as the lock); the
  record's group 5, point 1 (one dispatcher program holds at the kit's rate). Depends on S3b-18 and S3b-20.
- Opened: `brokers/rabbitmq/tasks.py` 296 to 334; `brokers/zeromq/queue.py` 55 to 80; `brokers/zeromq/server.py` 631
  to 642.

### S3b-20. Continuing a task is made safe to repeat: the record is read first
- From: `ACC-AR2` AR2-4 (X-095 `engine/processes/launcher.py` 23 to 142), AR2-21 (`engine/processes/control.py` 67 to
  104).
- In the field: before a worker rebuilds a process it loads its record. (a) If the record is already terminal the
  process is not run; the result is rebuilt from the record and returned ("not continuing process ... which is
  already terminated") [opened]; the case arises when the work was "already completed by another worker that however
  failed to send the acknowledgment" [account]. (b) If the record is gone, the task is acknowledged and not rejected,
  since rejecting "would cause the task to be resent and start to ping-pong between RabbitMQ and the daemon workers"
  [opened]. (c) If this worker already holds the process, the second task is acknowledged and dropped, on the
  assumption that "the process is still being run by this worker"; "this will only occur when the tasks is resent to
  the *same* daemon worker. If another worker were to receive it, no exception would be raised as the check is client
  and not server based" [opened]. (d) If the rebuild fails the record is marked excepted and sealed by hand, so that
  it is not left in its first state for ever [account]. A lost task can be made again by hand, which "can lead to
  multiple instances of the task being executed and should thus be used with caution", "only as a last resort"
  [account]. Sizes: none.
- In the kit: every start of a place first reads the ledger. A rule the kit could follow: a place already landed is
  not run and its result is returned from the record; an order for a place the ledger does not know is dropped and
  not sent back; a second order for a place this dispatcher already holds is dropped.
- Law carried: delivery at least once, plus a start that reads the terminal state first, gives at most one effect for
  work that finished. The hole stays: two live holders on two workers are not seen.
- Condition carried: met with one dispatcher on one machine, where the hole has no counterpart. With two dispatchers
  on one job (two sessions) the field's hole is the kit's. Not known: nothing here.
- Size carried: none.
- Group: 8. Also 10, and the record's group 2, point 5 ("once and only once").
- Competes with, depends on: the record's group 2, point 5 (a set of places closed during a round gives once-only
  with no lock) and its section 5, row 3; S2-16 (attempts compared by a checksum). Depends on S3b-21 (the terminal
  state has to be in the record before anyone is told).
- Opened: `engine/processes/launcher.py` 60 to 125.

### S3b-21. A checkpoint on every entry into a state, announced only after it is written; a store whose write order can leave garbage and never a dangling reference
- From: `ACC-AR2` AR2-7 (X-095 `engine/processes/process.py` 284 to 308, 554 to 659;
  `engine/processes/workchains/workchain.py` 91 to 124, 310 to 323), AR2-8 (`engine/persistence.py` 32 to 174).
- In the field: on entering a state the engine attaches outputs and sets the state on the record, then saves the
  checkpoint, then the time stamp, and only then broadcasts the change, because "parent processes may start running
  again before the state change is completed. It is possible that they will read the old process state and outputs
  that they check may not yet have been attached" [opened]. No checkpoint is written in a terminal state; there it is
  deleted and the record sealed [opened]. A failed checkpoint after the first is only logged: "you will not be able
  to restart in case of a crash until the next successful checkpoint" [account]. The store: the payload's reference
  on the record is a prefix plus its digest; "The bytes go in first, so the attribute never refers to a file that was
  not written"; the old file is discarded "Only now, since until the attribute refers to the new file the old one is
  what revives it"; deletion runs the other way, "Attribute first, matching the write: a kill leaves an unreferenced
  file, never a dangling reference"; an unchanged reference is still read back, since "mere existence cannot prove
  readability or digest integrity" [opened]. Conditions: differently from the 2020 paper as S5b's account has it (a
  text form stored on the record itself), this snapshot stores a binary payload as a file and the record holds only
  the reference; loading a checkpoint can run code, "Only load from trusted profiles" [account]. Sizes: a digest of
  64 hex characters.
- In the kit: the ledger's writes. Two rules the kit could follow: the record is written before the event that tells
  of it; a stored state is written content first, pointer second, old content last, and deleted pointer first.
- Law carried: write = (content, pointer, discard old); delete = (pointer, content); tell = after write. A crash
  between any two acts leaves at worst a file nothing points to. What becomes what: the parent that "may start
  running again", the dispatcher or a waiting step that reads a place's row on the event.
- Condition carried: met in full; all of it is a program's work and none of it hangs on the platform. What is
  checkpointed in the field is the whole state of a step function (a context of named values): the record's group 8
  asks that the kit's record be sufficient in the same sense, and this entry says nothing on whether it can be.
- Size carried: none.
- Group: 8.
- Competes with, depends on: S2-33, S3a-19, S5b-16 (state saved at every step boundary); S5b-12. S3b-20, S3b-22 and
  S3b-26 depend on it.
- Opened: `engine/processes/process.py` 554 to 600; `engine/persistence.py` 60 to 100, 157 to 168.

### S3b-22. A job as stages, each a state entry, each first reading the stored stage and skipping what is done
- From: `ACC-AR2` AR2-10 (X-095 `engine/processes/calcjobs/tasks.py` 57 to 413, 496 to 772;
  `engine/processes/calcjobs/calcjob.py` 620 to 653).
- In the field: a remote job is one waiting state entered again and again, with one command per stage: "UPLOAD ->
  SUBMIT -> UPDATE -> STASH -> RETRIEVE". Each stage is a state entry, so a checkpoint follows each (S3b-21). "The
  advantage of this design, is that the sequence is interruptable, meaning, the process can potentially come back
  and start from where it left off." Each stage's task first reads the job's stored state and skips work already
  done: the submit returns the stored job id if the job is already with the scheduler; the update returns done if
  retrieval has begun; the retrieval re-attaches an output that exists. Conditions: an error code from the
  submission itself ends the job at once, as "a non-transient problem"; a kill during the job retrieves what exists.
  Sizes: five stages [all account].
- In the kit: a place's life in stages (prepared, written, checked, landed), each a row state. A rule the kit could
  follow: each stage begins by reading the ledger and returns the stored result where its work is already there.
- Law carried: stage k runs only if the stored stage is below k; else it returns what is stored. What becomes what:
  the remote operation saved on resume, the request saved on resume (a written stage costs tokens, so skipping it
  saves them).
- Condition carried: met: the record's group 8, point 3 asks that no hand-over fall inside a unit; here hand-overs
  fall only at stage borders, where the state is stored. Not known: nothing here.
- Size carried: none.
- Group: 8 (point 3).
- Competes with, depends on: S5b-16; S2-33; S3b-20. Depends on S3b-21.
- Opened: account only.

### S3b-23. A passing failure is retried with doubling waits and then the work is paused with its state, not failed; a stop takes effect between steps
- From: `ACC-AR2` AR2-9 (X-095 `engine/processes/generic/process.py` 1096 to 1220, 1310 to 1365), AR2-11
  (`engine/utils.py` 241 to 289; `engine/processes/calcjobs/tasks.py` 88 to 118, 306 to 313, 391 to 409).
- In the field: every remote operation is wrapped in a retry: "If an exception is caught, the function will await a
  `asyncio.sleep` with a time interval equal to the `initial_interval` multiplied by `2 ** (N - 1)` where `N` is the
  number of excepted calls"; at the last attempt the exception is raised again [opened]. That exception is turned
  into a pause of the process, with its checkpoint saved, not into a failure [account]. Not retried: cancellations,
  and an error that "is not transient so we circumvent the exponential backoff"; a retried download starts in a
  fresh temporary folder, since "A retry into a partial directory can nest the complete download beneath stale
  files" [account]. Steps run one at a time ("synchronously with steps in its own process, and asynchronously with
  steps in other processes"); a pause asked for during a step sets an interruption that takes effect at the state,
  and a play before then cancels it [account]. Sizes: first wait 20 s and 5 attempts from the configuration; the
  function's own defaults 10.0 s and 5 [opened]. With 20 s and 5 attempts there are four waits, 20, 40, 80 and 160
  s, 300 s in all before the pause [the account's sum; it follows from the lines opened].
- In the kit: the passing failures are the platform's refusals (a rate limit, an overloaded service, a lost
  connection). A rule the kit could follow: they are retried on their own counter with doubling waits, apart from a
  place's tries at its check; after the last the place is paused with its state in the ledger; a failure that is not
  passing skips the waits; a retry starts from a clean copy.
- Law carried: w_N = w_1 x 2^(N - 1); time to the pause = w_1 x (2^(n - 1) - 1) for n attempts. Two classes of
  failure with two paths. No counterpart for one case: a spent token window opens again at its reset, hours away, and
  not within any such ladder; for that case the pause is the whole mechanism [mine].
- Condition carried: met: a program can tell the classes apart by the kind of error the platform returns (those
  pages are S4a's and S4b's, not read here). Not known: w_1 for this platform.
- Size carried: 300 s to the pause at the configured defaults, 150 s at the function's [mine]. A stop of a
  one-request worker takes effect within one request's time (Q13).
- Group: 5 (overload). Also 7, and new: running unattended.
- Competes with, depends on: S2-30 (the retry ladder); the record's group 3, point 4 (few tries at a check: another
  counter) and its section 5, row 8 (the first move under overload); S5b-15. Depends on S3b-21.
- Opened: `engine/utils.py` 241 to 289.

### S3b-24. One costly opening shared by all who ask within an interval; one status call for all who wait, never faster than a least interval
- From: `ACC-AR2` AR2-12 (X-095 `engine/transports.py` 28 to 143), AR2-13 (`engine/processes/calcjobs/manager.py` 31
  to 303).
- In the field: the first request for a connection schedules its opening after a wait ("Wait for safe interval, then
  open the transport"), opens it only "if transport_request.count > 0", and every request made in the meantime
  receives the same future [opened]: "it will open the transport and give it to all the clients that asked for it up
  to that point. This way opening of transports (a costly operation) can be minimised" [account]. Users are counted;
  at zero the entry is removed before the connection is closed: "This prevents a race condition where a new task
  could get a reference to a transport that is being closed" [opened]. Status is asked the same way: jobs that wait
  for a change register for an update; one call to the scheduler answers all of them; jobs that register while a
  call runs wait for the next. Law: `delay = max(minimum_interval - elapsed, 0.0)`, and zero before the first call
  [opened]. Conditions: "these guarantees only hold per runner": two workers, or two accounts on one machine, each
  open and poll on their own; a failed call hands the exception to every waiting job, and each then retries by
  S3b-23 [account]. Sizes: 15.0 s before a remote connection is opened, 0.0 s for a local one; a least polling
  interval of 10.0 s [account].
- In the kit: (i) the first worker of an area that needs the area's prefix causes one write of it, and workers that
  ask within the gathering interval ride on that write; (ii) one reading of the meter, or of the workers' states, per
  least interval serves every part that waits for it.
- Law carried: open at t_first + D; N who ask within D share one opening; close when the count returns to zero, the
  entry removed before the close. Poll: next at max(I - elapsed, 0). What becomes what: the connection, a cached
  prefix; D, the time a first request needs before a second can read what it wrote.
- Condition carried: (ii) is met. (i) hangs on Q5; for one way of starting helpers the platform's own tool does it
  (S5b-38: held until the first response has begun, at most 5,000 ms). As in the field it holds per dispatcher: two
  sessions do not share a gathering. Not known: D for a direct request.
- Size carried: [mine] ten workers on a prefix of 20 K: unshared, up to ten writes of 20 K; shared, one write and
  nine reads; the price is a wait of at most D for each. How a write and a read weigh is Q3.
- Group: 6 (1 (a), text already paid for). Also 2 and 5.
- Competes with, depends on: S3b-11; S3b-17; S5b-15 (one connection per machine with a least interval, from the
  paper); S5b-38; S2-10.
- Opened: `engine/transports.py` 85 to 143; `engine/processes/calcjobs/manager.py` 232 to 249.

### S3b-25. Watchers called with each status reading that can stop a running job and say whether its partial result is kept
- From: `ACC-AR2` AR2-14 (X-095 `engine/processes/calcjobs/monitors.py` 23 to 217;
  `engine/processes/calcjobs/tasks.py` 599 to 618, 670 to 699).
- In the field: a job may carry monitors, functions called with the job's record and a connection after each status
  update while the job runs. They run in order of priority; the first that returns something ends the round. Law:
  order key `(-priority, key)`; actions KILL ("no other monitors should be called"), DISABLE_ALL, DISABLE_SELF;
  flags say whether what exists is retrieved and parsed and whether the exit code is overridden; not retrieving
  while parsing is invalid. Conditions: called only while the job is with the scheduler; each call is itself a
  remote operation with S3b-23's retry; a job stopped by a monitor ends with its own exit code (150), which is among
  the codes that bar a result from reuse (S3b-28). Sizes: a least interval per monitor, a positive whole number of
  seconds [all account].
- In the kit: a program that looks at a worker while it runs (its stream, its registered reads) and can end it
  early, stating whether what it has written so far is kept and parsed. A rule the kit could follow: watchers in a
  fixed order, the first to speak ends the round, and work stopped this way is never served as a reused result.
- Law carried: order, first-speaks, three actions, two flags, and the bar on reuse. No law in numbers.
- Condition carried: met only for a worker whose progress shows while it runs: a streamed reply, or a session whose
  tool calls pass a hook (S4a's field). A one-request worker without a stream offers nothing to watch. Not known:
  which signs in a stream foretell a failed place.
- Size carried: none.
- Group: 3 (point 5, a look that acts before the writer has built on its own output). Also 2 (the lap of time), and
  new: enforcement outside the model.
- Competes with, depends on: S3b-47 (a time limit is the one watcher every system has); S2-11; the record's group 2,
  point 4. Depends on S3b-24 (ii).
- Opened: account only.

### S3b-26. A parent waits by event with a slow poll behind it; results keep the order of asking; the next step is released when all are in
- From: `ACC-AR2` AR2-15 (X-095 `engine/runners.py` 322 to 381), AR2-16 (`engine/processes/workchains/workchain.py`
  163 to 375; `awaitable.py` 19 to 68), AR2-22 (`engine/processes/graphs/run.py` 9, 196 to 420; read in part).
- In the field: to learn of a child's end the parent subscribes to the broadcasts of its terminal states, and "As a
  fail-safe, a polling-mechanism is used to check the state of the process, should the broadcast message be missed
  by the subscriber, in order to prevent the caller to wait indefinitely"; the callback is wrapped to run once only;
  the poll re-arms itself every interval until the record is terminal [opened]. This differs from the 2020 paper's
  "without the need to periodically poll" as S5b-15 carries it: the code keeps both. A step that starts children
  puts a placeholder for each into the context at the place where its value will go, so that a list keeps the order
  of asking "since ... the awaitables will not necessarily be resolved in the order in which they are added"; the
  step returns a wait if any placeholder exists; the chain resumes "when `self._awaitables` is empty"; after a
  reload from a checkpoint the pending ones are registered again [account]. A newer kind of process holds a graph
  fixed before the run and starts every step whose predecessors are done (`graph.predecessors(step_id) <= done`),
  "Each productive pass starts at least one previously undispatched step"; only the progress is checkpointed, not
  the graph or the inputs, with a version that has to match on reload [account]. Sizes: poll interval 60 s by
  default [account].
- In the kit: the dispatcher waits on its workers by their ending, with a slow timer behind; results fill slots
  fixed at hand-out; a step starts when all it depends on is done. A rule the kit could follow: any text put
  together from several workers' results is put together in the order of hand-out, never in the order of finishing.
- Law carried: wait = event or poll(I), the callback once; result i goes to slot i; ready(step) if and only if its
  predecessors are all in done. [mine] The slot rule has a use in the kit that the field does not have: text
  assembled in the order of finishing differs from run to run, and a prefix that differs in one token is not read
  from the cache (Q4); fixed slots keep it equal.
- Condition carried: met. The record's own note stands beside it: a waiting session re-reads its window at each wake
  (lines 1232 to 1233), so a poll made by a session costs a window each time and a poll made by a program costs
  none.
- Size carried: with the event lost, the delay is at most one interval, 60 s in the field.
- Group: 5. Also 8, 6, and new: the job's description kept apart from its running (progress kept apart from the
  graph).
- Competes with, depends on: S2-27 (a waiting parent holds no slot and does not poll); S5b-15; S2-1 (a gather that
  keeps the input's order); S2-3 (release by inputs); S3b-43 (replies returned in the order of the calls). Depends
  on S3b-21.
- Opened: `engine/runners.py` 322 to 381.

### S3b-27. A wrapper that runs, inspects with handlers in order of priority, and restarts only when a handler has dealt with the failure
- From: `ACC-AR2` AR2-17 (X-095 `engine/processes/workchains/restart.py` 33 to 460; `utils.py` 23 to 136).
- In the field: a wrapper runs a child, inspects it, and loops. Handlers are called from high priority to low; one
  limited to certain exit codes is skipped for others; a handler that acts returns a report, and may end the round.
  Law, the code's own matrix: a report with exit code 0 means restart and a report with another code means abort,
  whether the child succeeded or failed; no report and success means done; a failed child with no report is "an
  unhandled failure", whose action is `abort` by default, or `pause`, `restart_once`, `restart_and_pause` [opened].
  At the cap of iterations the wrapper aborts, or, if asked, resets the counter and pauses "for inspection"
  [opened]. Conditions: a child that raised or was killed ends the wrapper at once; every handler considered and its
  result are written to the record, one list per iteration; handlers of equal priority run in an order that "is not
  well defined" [account]. Sizes: 5 iterations by default; one more run under `restart_once` [account].
- In the kit: a place that failed is looked at by handlers keyed on which check failed and how. A rule the kit could
  follow: a handler that knows the failure changes the inputs and asks for another run; a failure that no handler
  knows is not run again by default; the handlers consulted are written to the ledger.
- Law carried: (success, no report) done; (any, report 0) restart; (any, report not 0) abort; (failed, no report)
  the set policy, abort unless set otherwise; at n runs, abort or pause. What becomes what: an exit code, the name
  of the check that failed with its outcome.
- Condition carried: met where checks are programs with named outcomes. Broken at one point: the field's failures
  come with codes from a finite list; wrong work by a model has no code unless a check names it (the record's group
  3: a fault no look can see passes every layer). Not known: the share of the kit's failures a handler could name.
- Size carried: 5 runs at most; by default an unknown failure gets none after the first.
- Group: 7 (the way back and the way out). Also 3 (point 4, few tries).
- Competes with, depends on: S3b-10 (the lighter path chosen by the attempt's number alone); S2-30; S5b-28 (failures
  sorted by the part they implicate); S3a-16; the record's section 5, row 4.
- Opened: `engine/processes/workchains/restart.py` 262 to 345, 379 to 414.

### S3b-28. The key of reuse: what goes into the hash, what is left out of it, and which finished work may serve
- From: `ACC-AR2` AR2-18 (X-095 `orm/nodes/caching.py` 17 to 159; `orm/nodes/process/process.py` 35 to 130;
  `orm/nodes/node.py` 843 to 940), AR2-19 (`orm/nodes/process/process.py` 41 to 112;
  `engine/processes/calcjobs/calcjob.py` 528 to 549), AR2-20 (`manage/caching.py` 148 to 204); `ACC-AR5` AR5-15
  (X-101 `src/paperqa/settings.py` 846 to 864), AR5-18 (`src/paperqa/docs.py` 156 to 435).
- In the field: the workflow engine hashes a piece of work from its class, its attributes less two lists, the hash
  of its files, the machine's id, and each input's hash under its label. Left out for a job: queue name, account,
  quality-of-service, priority, the limits of time and memory, the version; and the fields that change while it
  runs. A match is looked up among records of the same class; on a hit the attributes are copied, the files reused
  without copying, the outputs cloned, and the source noted; a job taken from the cache returns its stored exit
  status and is not run [account]. Which work may serve: "finished and sealed"; not one whose returned items are
  identities ("Matching input hashes do not guarantee the same returned node identities"); one whose containers
  still match their stored hashes ("Membership edits invalidate the root hash; older archives may have a stale
  hash"); one whose class still loads [opened]; and not one that ended with an exit code marked as barring reuse: no
  retrieved folder, out of memory, out of time, invalid account, node failure, stopped by a monitor, storing failed
  (100, 110, 120, 131, 140, 150, 160) [account]. A version declared by the job and its parser is written into a
  hashed attribute, so a changed version gives another hash [account]. Reuse is off by default and switched on per
  kind of work by patterns, the most specific pattern deciding and a tie being an error of configuration [account].
  The literature system names its stored index by a digest of every setting that changes what is stored (folder,
  embedding, parser, chunk size, overlap), so that changed settings make another index "instead of reusing a stale
  one", and keys a document by the hash of its content; a document already held is not added again [account, not
  opened].
- In the kit: the record's group 6, point 6: a place whose prefix, text and joins equal those of one already done is
  not run. A rule the kit could follow: the three lists below, kept by a program.
- Law carried: key = hash(kind of work; the inputs' hashes; every setting that changes the result; a version of the
  worker's instruction and of the check). Left out: what changes how it runs and not what it gives (slot, queue,
  limits of time and size). May serve: work that finished and is sealed, did not end on a failure of a resource or
  an early stop, and whose stored hash still equals the hash computed now.
- Condition carried: met as bookkeeping. Different at the root: the field's job is a fixed program, so an equal key
  means the same result; a model's reply differs from run to run (the record's limit for group 1), so an equal key
  gives a result that passed, not the result a new run would give. Not known: how often keys repeat within a job
  and across jobs.
- Size carried: none.
- Group: `new: invalidation and reuse` (S1's group). Also 6 (point 6).
- Competes with, depends on: S2-28; S5b-13; the record's line 1222 to 1223 (reuse keyed on command and inputs
  "cannot tell that an earlier output was changed afterwards": this code recomputes the stored hashes to tell).
  Depends on S3b-25 (a stopped job) and S3b-21 (sealed).
- Opened: `orm/nodes/process/process.py` 41 to 100.

---

## Part 3. Agent loops, rounds, critics, meetings and hand-offs (X-100 coscientist, X-097 BioDiscoveryAgent, X-096 Biomni, X-098 virtual-lab, X-101 paper-qa)

These archives hold systems built round one model session or a few. Read for how they organise work, they show
mostly the arrangement the record measures the kit against ("a session as it is", its method part 7), with its
bounds, and a few devices that take work out of the session. Entries of `ACC-AR4` and `ACC-AR5` are carried as
written; nothing in their archives was opened.

### S3b-29. One agent in a bounded loop over a transcript that is sent whole at every call
- From: `ACC-AR3` AR3-1 (X-100 `simple_implementation/coscientist.py` 41 to 91; `run.py` 14 to 33), AR3-3
  (`coscientist.py` 8, 25 to 39, 87 to 88), AR3-24 (X-096 `biomni/agent/a1.py` 1098 to 1143, 1380 to 1470, 1555 to
  1644), AR3-33 (`biomni/agent/react.py` 31 to 445).
- In the field: one list holds every message; each call sends the whole list (`messages=self.history`); every reply,
  tool output and error message is appended [opened]. The loop is `for i in range(max_steps)`; a message has to hold
  exactly one command; a message with none or several gets a fixed error text and the loop goes on, the error turn
  taking one of the steps [opened]. The second system is a graph of two nodes, generate and execute: each turn holds
  either a block of code or a solution; the code is run and its output appended as an observation; the model is
  called again with `[SystemMessage(content=system_prompt)] + state["messages"]`; "Code is the only way tools are
  called: the model imports and calls functions inside the code it writes" [account]. Its older form binds each tool
  as a native call and runs each in a process of its own [account]. Law: none stated; the bound is a count of steps.
  Conditions: the first archive calls itself a "simple implementation" [account]. Sizes: 10 steps; 500 graph steps
  in the second system, 50 in its older form; replies of up to 8,192 tokens; nothing limits the length of the
  history in either [account].
- In the kit: this is the worker of the record's R1, n requests on a window that grows. A rule the kit could follow
  is not in these entries; what they give is the arrangement's law and two levers on it: a cap on what each step
  adds (S3b-40), and several calls written as one piece of code, which lowers n for the same tool work.
- Law carried: [mine] with a first window w0 and a tokens added per step, input over n steps = n x w0 + a x n(n -
  1) / 2. The field bounds n and nothing else.
- Condition carried: met as a description of a held session. Not known for the kit: n and a per landed place (Q6,
  Q7).
- Size carried: [mine, for illustration] with the second system's cap of 10,000 characters per observation (about
  2.5 K tokens at four characters a token) a window of 200 K is full after about 80 steps, far short of its limit of
  500, and the input summed to that point is 80 x w0 + 2.5 K x 80 x 79 / 2, about 80 x w0 + 7.9 M. At the first
  system's 10 steps and 1 K a step: 10 x w0 + 45 K.
- Group: 7 (point 3, where a pass ends). It is R1 of the record's section 2.2.
- Competes with, depends on: S3b-32 (the prompt rebuilt from results); S3b-31 (the order fixed by the harness);
  S3a-30 (the step-by-step loop's two failures); S5b-23 (a cap on steps and time).
- Opened: `simple_implementation/coscientist.py` 25 to 91.

### S3b-30. A reply is checked by a program against a form and closed lists, a named error goes back, and each rejected reply takes a turn of a fixed budget
- From: `ACC-AR3` AR3-2 (X-100 `simple_implementation/tools.py` 1 to 55), AR3-4 and AR3-5 (the three recorded
  optimisation logs, columns `role` and `message`), AR3-25 (X-096 `biomni/agent/a1.py` 1444 to 1469), AR3-29
  (`biomni/tool/tool_registry.py` 1 to 89; `biomni/utils.py` 245 to 315); `ACC-AR5` AR5-3 (X-101
  `src/paperqa/agents/main.py` 263 to 327), AR5-10 (`src/paperqa/core.py` 19 to 124, 305 to 349), AR5-23 (X-102
  `src/aviary/tools/utils.py` 24 to 147).
- In the field: (a) A tool is a name, a usage text and a call from string to string; a tool's failure comes back as
  a string and not as an exception, and an added tool is wrapped to return a result or an error [account]. (b) In
  the recorded runs the reply is fixed to one object: a free-text field, and fields whose values have to come from
  closed lists given in the prompt. The harness checks every reply before acting on it: a reply not in the form gets
  the form back; a value outside its list gets "This <field> is not available. Please choose one of the following:
  <list>"; a combination that cannot be run gets a refusal. Every run has exactly 42 messages, 20 replies whatever
  they hold, so a rejected reply takes a turn of the budget; the order of the options in the prompt differs between
  runs (8, 12 and 14 different orders) [account]. (c) A reply without the required tags gets a fixed correcting
  message; the code means to end the run after two such corrections, but it counts model messages that contain
  "There are no tags", while the correction is added as a user message that reads "But there are no tags" [opened]:
  neither the kind nor the letter case matches, so that stop does not fire on the corrections and the graph's step
  limit is the stop that remains. (d) A malformed choice of tool is one named error: exactly one choice, an expected
  finish reason, a message that converts; the caller retries that error alone, up to five attempts [account]. (e)
  Before a reply is given up, a parser repairs common deviations: code fences, a score written as a fraction,
  missing or doubled commas, a key that only resembles the wanted one [account]. Sizes: the counts under "Size
  carried"; caps of 2, 5, 7 and 20 tries in four of these codes.
- In the kit: a worker's reply has a fixed form whose values come from lists the prompt gives (place ids, file
  names, symbol names), and a program checks it whole. A rule the kit could follow: repair by program first; then
  the named error with the valid list, and one more request; then a cap.
- Law carried: the order of remedies by cost: a program's repair (no tokens), a named error and another turn (one
  more request on the same window), a stop. With a share f of replies rejected and a budget fixed in turns, the
  accepted work per budget is (1 - f) and the requests per accepted reply are 1 / (1 - f): the record's law of a
  station to which work returns (group 7, point 4), at the level of single replies.
- Condition carried: met: the kit's values are closed lists a program holds. Where the platform enforces the form
  of a reply (S4a's and S4b's field, not read here) the form's share of f is zero by construction and the check of
  the lists remains. Not known: f for the kit's forms and models.
- Size carried: [mine, from the account's counts; each model's counts sum to 20 per run] accepted replies of the
  stronger model: 2,806 of 2,820, 3,289 of 3,300, 2,976 of 3,000, that is 99.5, 99.7 and 99.2 %. Of the weaker
  model: 702 of 860, 206 of 1,400, 428 of 1,560, that is 81.6, 14.7 and 27.4 %, or 1.2, 6.8 and 3.6 requests per
  accepted reply. These are models of 2023 on another task: they show that the share lost to form differs between
  two models by two orders and between two prompts for one model five-fold; they are not figures for the kit.
- Group: new: enforcement outside the model. Also 3 (a check by a program) and 7 (point 4).
- Competes with, depends on: S3b-34 (the valid part kept); S3b-42 (a failed member dropped); S2-13 (errors raised
  at the earliest stage a program can see them); S3a-40; the record's section 5, row 4.
- Opened: `biomni/agent/a1.py` 1444 to 1469; `simple_implementation/coscientist.py` 62 to 91.

### S3b-31. Where the order of steps is known, the harness runs them in that order and the model only fills in arguments
- From: `ACC-AR5` AR5-1 (X-101 `src/paperqa/agents/main.py` 91 to 152; `agents/env.py` 274 to 290), AR5-2
  (`agents/main.py` 186 to 260); `ACC-AR3` AR3-15 (X-097 `tools.py` 716 to 839; `get_lit_review.py` 121 to 226).
- In the field: one system offers three kinds of agent over the same environment; the first is "No agent, just
  invoke tools in deterministic order": the model is asked for search queries, the harness runs one search per
  query, then one gathering of evidence with the original question, then one answer, and the model fills in only
  the closing call. The step cap "is not applicable" to it. The index is built once before any agent starts, "and
  then all tools won't need to rebuild it"; a reset deliberately does not build it, "as sometimes we asyncio.gather
  over this method, and our current design ... could hit race conditions because index building does not use file
  locks". In another system two kinds of outside lookup are run by the loop itself on fixed rounds, not chosen by
  the model: in the first rounds the model writes a one-line query, a few sources are fetched and each is summarised,
  and the summaries, growing over the rounds, go into every later prompt; from the second round a second lookup is
  run on the successes so far. Conditions: the fixed order allows "no revision of the search after seeing results";
  a run that produced no successful answer is marked unsure. Sizes: 3 proposed searches; 4 sources a query; the
  first lookup in rounds 0 to 4 only [all account].
- In the kit: the steps of a place whose order does not depend on what is found (gather the place's text, its
  margins and its checks; write; check) are run by the harness. A rule the kit could follow: a model request supplies
  only what a program cannot (a query, the change), and what all workers need is prepared once before any starts
  and not again during the round.
- Law carried: [mine, by R1] a fixed sequence of k steps costs at most k requests, each on a small window of its
  own, and none where a step is a program's; a loop pays its growing window at every step (S3b-29). The record reads
  another system the same way from the other side: where a model's steps come out the same every time they are a
  program (lines 1139 to 1141).
- Condition carried: met where the order is fixed. Broken where what is found changes what is done next: the
  field's own limit. The closing of preparation during a run is the record's group 2, point 5, and the field's
  reason for it is the same (two builders at once).
- Size carried: none.
- Group: new: when the plan is made. Also 2 (point 5) and 5 (point 2: the centre made of model turns is taken off
  the default path).
- Competes with, depends on: S3b-29; S2-25 (a plan fixed before the run, a greedy queue, or assignment that follows
  the run); S2-9; S3a-29. Depends on S3b-50 (the index).
- Opened: account only.

### S3b-32. Rounds whose only state is a file that grows by one batch; the prompt is rebuilt whole from the results and no earlier reply is carried
- From: `ACC-AR3` AR3-9 (X-097 `tools.py` 628 to 697, 922 to 926; `research_assistant.py` 133 to 168), AR3-10
  (`tools.py` 683 to 808; `research_assistant.py` 34 to 45), AR3-6 (X-100 `optimization/Suzuki/prior_information.csv`,
  message 0).
- In the field: each round the agent proposes a batch from a fixed pool; each item's result is read from a stored
  table. Between rounds the only state is one file per round that holds every item tested so far: the next round
  loads it (`np.load(log_dir + '/sampled_genes_'+str(curr_step)+'.npy')`), looks the results up and counts the
  successes; the round ends by saving the file of the next round as the old content plus the batch [opened]. Each
  round's prompt is built anew: `prompt = 'Step {}\n '.format(curr_step)`, the fixed opening, then "All tested
  genes and their measured log fold change are", then the successes with their count, then the round's instruction
  [opened]. The model's earlier replies (its reflection, its plan, its choices) are not put back; the code that
  would have appended them "sits inside a string literal and does not run" [account]. In the other system one
  variant of the recorded runs puts earlier results into the first message as a table [account]. Sizes: 6 rounds and
  32 items a round by default, 5 and 128 in the documented runs, from a pool of 18,939; the plan section "at most 5
  sentences"; the table of the other system 10 rows, in 228 runs against 235 without [account].
- In the kit: a round's request is built by a program from the ledger, with nothing of the earlier worker's words in
  it; the state between rounds is a file that only grows. A rule the kit could follow: results cross a round, replies
  do not.
- Law carried: file(r + 1) = file(r) + batch(r). [mine] The window of round r is the fixed opening plus the results
  of the rounds before it, so input over R rounds is R x w0 + b x R(R - 1) / 2 with b the tokens of one round's
  results: the form of S3b-29's law, with b in place of a, where a also holds every prompt and reply.
- Condition carried: met: v2's "the worker holds nothing" (D92). The field does it where a result is a number in a
  table; whether what a coding job has to pass on can be put as results alone is the question of the record's group
  8 (a sufficient record), and this entry does not answer it. What the field gives up is plain: the earlier
  reasoning.
- Size carried: [mine] at 128 items a round the table holds 640 rows before the last of 5 rounds, under the 1,500 of
  S3b-33.
- Group: 8. Also 4 (rounds) and 3 (point 3: the writer's history is not shown).
- Competes with, depends on: S3b-29; S3b-38 (a summary as the hand-off); S3a-11 (what a successor is given); S5b-18
  (the worker as a function).
- Opened: X-097 `tools.py` 689 to 707, 762 to 774, 922 to 926.

### S3b-33. Past a set size the results are replaced by summaries from a cheaper model, a count of progress per round, and an instruction to change approach when the count stops rising
- From: `ACC-AR3` AR3-11 (X-097 `tools.py` 764 to 806).
- In the field: `if len(gene_readout) < 1500:` the table goes into the prompt whole; otherwise a cheaper model
  writes one summary of the failures and one of the successes ("Summarize this in a few lines to find some common
  pattern in these which will aid in the next steps"), and the prompt gets the two summaries, "the progression of
  the number of cumulative hits", and "If you see the number of hits not increasing a lot over the past few rounds,
  rethink your design strategy ... you are exploiting only one mode in the distribution" [opened]. Condition: the
  same branch also tells the model "You will not be shown the results until the end of all the rounds", in the
  prompt that carries the summaries [opened]. Sizes: 1,500 rows; two summarising calls a round above it, by the model
  named `claude-1` [opened].
- In the kit: what a later round is shown of earlier results once they outgrow a size. A rule the kit could follow:
  below the size the results whole; above it, summaries by a cheaper model, with the series of the round-by-round
  count kept exact.
- Law carried: if size < theta: the table; else (summary of failures, summary of successes, the series of the
  cumulative count). The field has no law for theta and none for what a summary may lose.
- Condition carried: the record's group 8 names the risk in its own terms: a record that is too coarse loses the
  slow things, and a summary "in a few lines" of 1,500 rows is such a coarsening; the field offers no measure of the
  loss. Met: the series of counts is a program's and stays exact.
- Size carried: theta = 1,500 rows in the field. For the kit theta is a number of tokens to be set from the window's
  good range, which these entries do not give.
- Group: 9 (a) (a summary stands for a far group). Also 8.
- Competes with, depends on: S3b-32; S3b-41; the record's opening rule of 9 (a), which opens by estimated error and
  not by size; S2-18 (rounds that stop unproductive runs). Depends on S3b-46 (the cheaper model).
- Opened: X-097 `tools.py` 762 to 806.

### S3b-34. The valid part of a reply is kept and only the remainder is asked for; in the last tries the model chooses from a closed list
- From: `ACC-AR3` AR3-12 (X-097 `tools.py` 520 to 606, 841 to 945).
- In the field: a reply counts only if its solution section is found. Its items are kept only if they are in the
  pool, not tested before and not already held for this round: `new_genes_pred = list(set(gene_next_sample) -
  set(gene_sampled) - set(curr_sample))`. If the batch is still short the next try's prompt adds: "You have so far
  predicted {} out of the required {} genes for this round ... Please add {} more genes to this list". In the last
  four tries (`if itr >= args.prompt_tries - 4:`) the model is given a shortened list of what is still untested to
  choose from; if every try fails the round's file is saved unchanged [opened]. Conditions: the list the prompt
  calls "previously tested" is in fact the proposed names that were not in the pool [opened; the account notes it].
  Sizes: 20 tries; the switch at the last 4; the shortened list made by a cheaper model in blocks of 1,000, 20 kept
  per block [account].
- In the kit: a reply that is right in part is neither thrown away nor sent back whole. A rule the kit could follow:
  a program keeps what passes its check and asks only for what is missing; after a set number of tries the request
  changes from an open proposal to a choice from a list a program made.
- Law carried: held = held + (proposed and in the pool, less done, less held); ask for n - |held|; at try T - 4 the
  form of the request changes. This is the record's group 7, point 1 (a worker does what it does right and the rest
  goes round), with the sorting done by the harness.
- Condition carried: met where the parts of a reply can each be checked alone by a program (here, membership of a
  set). Broken for a code change whose parts are not independent as list items are. Not known: which of the kit's
  replies have parts of that kind (a list of places found, a list of tests named).
- Size carried: T = 20 with the switch at try 16. The record's group 3, point 4 (few tries) is about tries at a
  check of rightness; these are tries at completeness of a list.
- Group: 7 (point 1). Also new: enforcement outside the model.
- Competes with, depends on: S3b-30; S5b-19 (the hand-back as an output with a value); the record's section 5, row
  4.
- Opened: X-097 `tools.py` 583 to 606, 905 to 945.

### S3b-35. A critic of the same model, over the same record, whose reply replaces the work or sends the run back
- From: `ACC-AR3` AR3-13 (X-097 `tools.py` 947 to 1036), AR3-30 (X-096 `biomni/agent/a1.py` 1289, 1568 to 1629);
  `ACC-AR4` AR4-3 (X-098 `src/virtual_lab/run_meeting.py` 80 to 84, 99 to 102, 164 to 180, 241 to 243; `prompts.py`
  17 to 23, 261 to 321).
- In the field: three codes, one form. (a) After the batch is filled a second prompt shows the results and the
  planned batch: "As an advisor, please critique this plan and suggest some changes to it ... Give an updated
  selection ... Please do not critique/make changes if there is no need to make a change"; its reply goes through
  the same filling loop and overwrites the round's file. It is called with `model = args.model`, the proposer's
  model [opened]; the old account has "A second model, the critic" (`FIELD-PUBLISHED-SYSTEMS.md` line 116 [opened]).
  Its prompt lacks the outside lookups the proposer saw [account]. (b) After a solution, "feedback =
  self.llm.invoke(messages + [HumanMessage(content=feedback_prompt)])" with "Critic harshly on what could be
  improved?"; the reply is added as a user message that begins "Wait... this is not enough to solve the task", and
  the run goes back to generating [opened]. (c) One agent and a built-in critic alternate on one shared transcript;
  the critic is told "Only provide feedback; do not implement the answer yourself"; the exchange ends by count, and
  "The code has no acceptance test" [account]. Sizes: 2R + 1 calls for R rounds in (c); in all three the default is
  no critic (a flag that is false, 0 rounds, 0 rounds) [account].
- In the kit: a look by a model (v2's part 10). What these entries give is the form such a look has in three
  published codes, to set beside the record's list of what makes a look independent (group 3, point 3).
- Law carried: none; the field states no miss share for any of the three. Against the record's list: the same model
  in all three; the writer's whole history in view in (b) and (c), the results and the plan in (a); a failed product
  mended in the same window in (b) and (c) and overwritten by the critic's own in (a), never discarded and made
  again; no statement that the critic looks for another kind of fault.
- Condition carried: by the record's own conditions none of the three counts as a layer; each is a second writer
  (a) or a prompt to continue (b, c). Not known: what such a critic misses (the record's Q10 for this form).
- Size carried: 2R + 1 calls; in (b) and (c) each call re-reads the whole transcript (S3b-29).
- Group: 3 (point 3).
- Competes with, depends on: the record's section 5, row 10 (a look by a model: never a gate, or a layer if made
  independent and proof-tested); S3a-14; S3a-55 (a judge that knows the outcome); S5b-21.
- Opened: X-097 `tools.py` 960 to 986; X-096 `biomni/agent/a1.py` 1576 to 1600. The third system: account only.

### S3b-36. A lookup named in a fixed slot of the reply: the harness cuts the reply there, runs the lookup, and has the same reply continued
- From: `ACC-AR3` AR3-14 (X-097 `tools.py` 848 to 890, 284 to 298; `research_assistant.py` 47 to 101, 381 to 390).
- In the field: the reply format has a slot between the plan and the solution where the model may name one thing to
  look up. When the slot is filled the harness keeps the reply up to the solution, runs the lookup, appends its
  output, and calls the model again with the prompt plus that partial reply, so that the solution is written after
  the lookup's result: `completion_pre = completion.split("4. Solution:")[0]`, `completion_pre = completion_pre +
  "Gene Search Result:" + gene_search_f(...)`, `completion_post = complete_text(prompt_try + anthropic.AI_PROMPT +
  completion_pre + "\n\n3. Solution:", ...)` [opened]. Conditions: one kind of lookup per run, set by a flag; the
  continuation is asked for under the number 3 where the format has 4 [opened]. Sizes: 10 items returned by the
  lookup [account].
- In the kit: a request's reply has a slot in which the worker names what it needs to see (a symbol across a
  border); the harness cuts the reply there, a program fetches the text, and the reply is finished in a second
  request that carries the prompt, the partial reply and the fetched text. A rule the kit could follow: one lookup
  per reply, served by a program, the request being its own record of what was read.
- Law carried: two requests for a place with a lookup, the second = prompt + partial reply + result. [mine] Its cost
  is one more read of the prompt (a cached read if Q5 holds) plus the partial reply, against a further turn of a
  growing window.
- Condition carried: needs a reply that can be continued from a given beginning, a platform fact these entries do
  not settle. Met in purpose: v2's registered read across a border (D98) is this read with its record. Not known:
  how many lookups a place needs (one in the field, by construction).
- Size carried: 1 lookup; 10 items.
- Group: 9 (a) (a node opened on demand). Also 1 (the margin and its registered read).
- Competes with, depends on: S3b-45 (everything chosen before the run); S3b-13; S2-38 (disclosure on demand).
- Opened: X-097 `tools.py` 855 to 866.

### S3b-37. A meeting: a lead and members speak in fixed order over a set number of rounds on one shared transcript, each behind its own persona
- From: `ACC-AR4` AR4-1 (X-098 `src/virtual_lab/agent.py` 1 to 64; `prompts.py` 9 to 23), AR4-2
  (`src/virtual_lab/run_meeting.py` 34 to 270; `prompts.py` 159 to 258).
- In the field: an agent is four fields (title, expertise, goal, role) made into one sentence that goes to the model
  as the system message; it has no other state. A team meeting is the list of the lead and the members; the loop
  runs rounds + 1 times and in each pass every agent speaks in list order; before each call the speaker's own
  system message is put in front of the whole shared list (`agent_messages = [agent.message] + messages`), so every
  agent sees every earlier turn in full. The lead opens, "synthesize[s] the points raised by each team member,
  make[s] decisions", and alone writes the closing summary; members "can and should (politely) disagree" and may
  pass. Law: calls per meeting = (1 + members) x rounds + 1. Conditions: the calls run one after another; there is
  no retry, time limit or error handling, so a failed call ends the meeting with nothing saved; no check that a
  member answered, and no vote. Sizes: two agents built in; rounds default 0 in the function and 1 in the opening
  prompt [all account].
- In the kit: several model voices on one question. These entries give the form and its count; no rule for the kit
  follows from them beyond the two statements below.
- Law carried: calls = (1 + m)R + 1, in one line (the share s of the record's group 1 is the whole), with input
  growing as the square of the turns (S3b-56). [mine] Each call begins with a different system message, so under the
  cache's exact-prefix rule (Q4) the shared transcript behind it is not a shared prefix: the field's order, persona
  first and shared text after, is the reverse of the record's group 6 order (most shared first).
- Condition carried: every later speaker has read every earlier turn, so the voices are not independent looks in
  the sense of the record's group 3, point 3. The record's group 10 finding (talk between running workers does not
  carry) is about workers that write at the same time; a meeting is a single line and is not that case.
- Size carried: [mine] three members and three rounds: 13 calls.
- Group: 10. Also 3 and 6.
- Competes with, depends on: S3a-10 (talk between workers at work); S3b-35; S5b-36. Depends on S3b-38 for what
  leaves the meeting.
- Opened: account only (a partial account; its archive was not opened).

### S3b-38. What passes from one run to the next: a summary with fixed sections, saved once at the end; several runs merged by one more call; the result taken from the record by a second call
- From: `ACC-AR4` AR4-4 (X-098 `src/virtual_lab/prompts.py` 27, 54 to 84, 138 to 156; `utils.py` 299 to 320), AR4-5
  (`prompts.py` 29, 34 to 51), AR4-10 (`utils.py` 323 to 340; `run_meeting.py` 259 to 270); `ACC-AR3` AR3-31 (X-096
  `biomni/agent/a1.py` 1942 to 1960).
- In the field: a meeting's output is its last message. The lead's closing prompt fixes its sections: the agenda
  restated; the members' input ("This is to ensure that key details are preserved for future meetings"); one
  recommendation, which "can conflict with the input of some team members as long as it is well justified"; an
  answer and a justification per question; next steps. A later meeting receives earlier ones only as such summaries,
  each wrapped in begin and end marks and placed before the agenda; "A new `run_meeting` starts with an empty
  `messages` list". The transcript is saved once, after the last turn: "A meeting that fails part-way saves
  nothing". A merge prompt asks for "a single answer that merges the best components of each individual answer" out
  of the summaries of "multiple separate meetings about the same agenda", with each component traced to its source;
  how many such meetings are run, and how, is in a notebook the account's reader did not finish. In another system
  the result in its required form is not parsed from the reply: one more call reads the whole log and answers in a
  given structure. Sizes: none; no limit on a summary's length or on the number passed in [all account].
- In the kit: what crosses from one worker or round to the next. The entries give three forms: a summary in fixed
  sections written by the last speaker; a merge of parallel runs by one unchecked model call; an extraction by a
  further call over the whole record.
- Law carried: none in numbers. The forms, with the agenda and the rules repeated in the closing prompt.
- Condition carried: the record's group 8 asks for a sufficient record made of facts from programs (its point 6:
  statements a model derives from several workers' outputs were right 57.9 % of the time, lines 842 to 844). Here
  the record is a model's summary, and the merge is a model's statement over several summaries: the weakest kind by
  that point. Saving only at the end loses the whole run at a crash; S3b-21 is the opposite arrangement.
- Size carried: none. [mine] The extraction by a second call re-reads the whole log once more (S3b-29).
- Group: 8. Also 4 (variants in parallel, then merged).
- Competes with, depends on: S3b-32 (results only); S3b-21; S3a-11; S3a-12 (joining after the fact: concatenate,
  merge, a model that reconciles); S3a-23; the record's group 4, point 6 (losers kept as spares, where the merge
  blends them).
- Opened: account only.

### S3b-39. A request made of three separate blocks (the task, questions that must be answered, rules that must be followed), given at the start and again at the end
- From: `ACC-AR4` AR4-6 (X-098 `src/virtual_lab/prompts.py` 31, 87 to 135, 324 to 331).
- In the field: each meeting takes an agenda, questions that "must be answered" and rules that "must be followed";
  each is its own numbered block, placed in the opening prompt and again in the closing one "As a reminder". One
  fixed set of rules is shipped for meetings that write code (self-contained and complete; nothing undefined; no
  pseudocode; no hard-coded examples; values read from the command line; well documented), and one prompt for a
  revision "without changing anything else". Condition: the rules are checked only by the critic's prompt and by the
  model; "The library does not run, test or lint the code the agents write". Sizes: 6 rules [all account].
- In the kit: the form of a work order. A rule the kit could follow: the three kinds of content kept as three
  blocks, so that a program can check the reply block by block (an answer for every question, a check for every
  rule).
- Law carried: none. No counterpart for the repetition in a one-request worker: with a short prompt nothing lies
  between its start and its end [mine].
- Condition carried: met in form. The field leaves the rules unchecked; in the kit rules of this kind (nothing
  undefined, no stub) are checks a program can run (S3b-30).
- Size carried: none.
- Group: 9 (what a worker is given: the form of the order).
- Competes with, depends on: S3b-30; S3a-9 (a runnable check of "done" in the worker's hands); S2-14 (done means the
  declared outputs pass their declared checks).
- Opened: account only.

### S3b-40. Where a worker's effects live: one namespace kept across steps, an isolated copy rerun whole, or a backup with undo; and a cap on what comes back
- From: `ACC-AR3` AR3-26 (X-096 `biomni/agent/a1.py` 1471 to 1553; `biomni/tool/support_tools.py` 1 to 138;
  `biomni/utils.py` 25 to 243), AR3-18 (X-097 `tools.py` 161 to 267); `ACC-AR5` AR5-32 (X-102
  `packages/notebook/src/aviary/envs/notebook/env.py` 129 to 272; `config.py` 1 to 13).
- In the field: (a) Code written by the model runs in one dictionary kept across all steps, so that variables
  persist; each run is a thread joined with a time limit, and stopping a thread by force "is a bit dangerous and not
  100% reliable"; threads are used, not processes, so that the variables persist [account]. (b) Another system
  copies the work folder to a temporary one, "an isolated workspace that will be mounted in the container", runs the
  agent's calls one at a time, and after an edit reruns the whole notebook [account]. (c) A third copies a file to a
  backup named with the time before every edit, returns the difference to the model ("please check if the edit is
  correct and desirable"), and undoes by restoring the newest backup; the edit itself is another model rewriting the
  whole file, with "#TODO: handle long file editing" [account]. A cap on what returns: `if len(result) > 10000:` the
  first 10,000 characters with a note [opened]; 3,000 characters in (b), since "Some R error messages can be 100,000
  of characters" [account]. Sizes: time limits of 600 s in (a), 300 s and 600 s in (b); backup names to the second
  [account].
- In the kit: v2's workers propose and a program applies the proposal in a copy. These entries set three forms
  beside it, each with what it allows.
- Law carried: (a) state carries between steps; no clean stop; not two at once. (b) Any step can be made again from
  clean; one at a time; the cost of a rerun grows with the work done so far. (c) One step back, by the newest
  backup. Cap: returned text = the first C characters, with a note that it was cut.
- Condition carried: the kit meets (b)'s isolation by v2 (the record, group 7: with proposals applied in a copy
  "the undoing is exact"). (a)'s persistence is what a one-request worker gives up. Not known: nothing here.
- Size carried: C = 10,000 and 3,000 characters. [mine] A cap in characters bounds the a of S3b-29's law.
- Group: 7 (undoing; the way back). Also 8 and 9.
- Competes with, depends on: S2-6 (a unit works in a place of its own); S3b-47; S3b-43 (one at a time); S5b-23.
- Opened: X-096 `biomni/agent/a1.py` 1519 to 1526.

---

## Part 4. Parallel maps, tools side by side, environments, limits, grading and accounting (X-101 paper-qa, X-102 aviary, with entries of the other archives)

Nothing in the paper-qa, aviary or virtual-lab archives was opened here (the brief's note on `ACC-AR4` and
`ACC-AR5`); blocks that rest on them alone say "account only".

### S3b-41. A long text read by a map over blocks with a cheaper model, each block's finding scored against the question, the zeros dropped, the top few kept, one call to join
- From: `ACC-AR3` AR3-16 (X-097 `tools.py` 94 to 136; `get_lit_review.py` 86 to 118), AR3-23 (`get_gene_summary.py` 1
  to 101), AR3-34 (X-096 `biomni/agent/env_collection.py` 12 to 313); `ACC-AR4` AR4-8 (X-098
  `src/virtual_lab/utils.py` 22 to 158; `run_meeting.py` 200 to 232); `ACC-AR5` AR5-8 (X-101 `src/paperqa/docs.py`
  437 to 586; `settings.py` 95 to 163), AR5-11 (`docs.py` 588 to 721; `settings.py` 1179 to 1250).
- In the field: (a) A text too long for one call is cut into fixed blocks; each block goes out with the reader's
  question and the rule "Only describe what is objectively confirmed by the file content. Do not include guessed
  numbers. If you cannot find the answer to certain parts of the request, you should say "In this segment, I cannot
  find ..."."; a last call merges the block findings. (b) Another code cuts into overlapping chunks, sends them one
  after another with "it's better to return NO tasks than to include tasks that aren't extremely common", and asks
  for one consolidated object, with fallbacks when the reply is not in form. (c) The literature system retrieves
  chunks by a diversity-weighted search, fetching twice what it keeps; each match is summarised and scored 0 to 10
  by the summary model, all matches at once under a cap (`gather_with_concurrency(answer_config.
  max_concurrent_requests, [...])`); kept are those with `c.score > 0` that are not already held. The agent that
  chooses tools is shown only the top-ranked evidence; for the answer the contexts are sorted `(-x.score,
  x.text.name)`, cut to a number of sources and to those at or above a cutoff; if nothing is left the answer is a
  fixed "cannot answer" and no model is called. (d) A search tool asks for twice the wanted number of sources, skips
  those that fail, stops at the number, and keeps named sections only; a turn holds at most one round of tool use.
  (e) One code makes per-item summaries in a pool of threads with a cache of fetched pages; it is not called by its
  loop. Conditions: in (a) the block label is the literal text `{idx}` as the code stands. Sizes: (a) 200 lines or
  2,000 characters a block; (b) 4,000 characters with 400 of overlap; (c) 10 chunks retrieved, 4 calls at once, the
  top 1 shown to the agent, 5 sources at most in the answer, cutoff 1, a summary of "about 100 words", chunks of
  5,000 characters with 250 of overlap; the paper's own runs used other settings (S5a's account) [all account].
- In the kit: what a worker is given of text far from its place. A rule the kit could follow: a cheaper model reads
  each chunk against the place's question, in parallel and bounded; a program drops the zeros, ranks, and puts only
  the top few into the dearer model's window; where nothing scores, the dearer model is not called.
- Law carried: map over k chunks at width c; keep score > 0; rank; give the top n at or above the cutoff; none
  left, no call. Fetch 2k to end with k after filtering. What becomes what: the summary model, the model of the
  repository's "extract into a fixed schema" route (CLAUDE.md rule 5); the score, a stand-in for the record's
  estimated error of leaving a node unopened (group 9 (a)).
- Condition carried: met in form. Broken where the record says it is: one far line can matter wholly, and a summary
  of about 100 words can drop it. Not known: the share of misses at a given n (the record's measurement 14).
- Size carried: [mine, from (c)'s defaults] 10 chunks of 5,000 characters are 50,000 characters read by the cheaper
  model in 10 calls; at most 5 summaries of about 100 words, some 3,000 characters, reach the answer's window:
  about a seventeenth of the text. The model that chooses the next step sees one.
- Group: 9 (a). Also 4 (the funnel) and `new: locating` (S1's group).
- Competes with, depends on: S3b-13; S3b-33; S3b-45; S5b-25 (a funnel of filters, precision before recall); S3a-38;
  S2-9. Depends on S3b-42 and S3b-46.
- Opened: account only.

### S3b-42. In a parallel map with more members than are needed, a failed member is classified, retried once with its failure shown, or dropped
- From: `ACC-AR5` AR5-9 (X-101 `src/paperqa/core.py` 127 to 400).
- In the field: an error in making one context is of three kinds: a reply not in form (retryable), a timeout (not),
  a failure of the provider (not). A retryable failure is tried once more with "In a prior attempt, we failed with
  this failure message: ..." added; a second failure, or one that is not retryable, returns no context: "feel free
  to just ignore this message, as many contexts are concurrently made and we're not attached to any one given
  context". The failed attempt's usage travels on the error "so we can cost track across retries". Law: `if not
  exc.retryable: ... return None`; else one more call; "Failed twice to create a context". Sizes: one retry [all
  account].
- In the kit: among the M variants of a place, or the k chunks of S3b-41, a member that fails is not mended. A rule
  the kit could follow: classify the failure by a program; one more try, with the failure shown, for a fault of
  form only; then the member is dropped and its tokens stay in the count.
- Law carried: tries at most 2 for a fault of form and 1 for any other; the map goes on with the members that
  remain. It holds because there are more members than are needed.
- Condition carried: met wherever the kit runs in excess (the record's group 4: M variants from the pass share;
  group 2: places prepared in excess). Broken for a place that has one attempt and no spare, where a dropped member
  is a hole. Not known: the share of members lost at the kit's widths.
- Size carried: one retry.
- Group: 4 (excess as the routine). Also 3 (point 4, few tries).
- Competes with, depends on: S3b-27; S3b-10; S3b-30; S5b-23 (a cut attempt is dropped, not mended). Depends on
  S3b-56 for the count.
- Opened: account only.

### S3b-43. Tools declare whether they may run side by side; one action's calls run under a reader-writer lock; the replies come back in the order of the calls
- From: `ACC-AR5` AR5-5 (X-101 `src/paperqa/agents/tools.py` 95 to 114, 225 to 275, 389 to 430; `agents/env.py` 309 to
  346), AR5-22 (X-102 `src/aviary/env.py` 161 to 356; `src/aviary/utils.py` 534 to 578; `src/aviary/tools/base.py`
  353 to 366).
- In the field: each tool carries a flag that says whether it may run at the same time as other tools. The
  environment runs all tool calls of one model action together; a call takes a read lock if its tool is safe and a
  write lock otherwise; the lock "allows execution of multiple readers or a single writer. When a writer is
  executing, it will block all readers and writers". Law: `concurrency_lock.read_lock() if tool.concurrency_safe
  else concurrency_lock.write_lock()`; a writer waits `while self._writer or self._readers > 0`, a reader `while
  self._writer`; the replies are returned `sorted(..., key=lambda x: call_ordering.index(x.tool_call_id))`,
  whatever order they finished in. Conditions: a call to a tool that does not exist is answered without running; an
  exception in a tool is raised or, if so set, returned to the model as text; the flag's default is "safe" in the
  framework and "not safe" in the system built on it ("Be careful when enabling"), whose search tools set it with
  the reason "The only stateful operation on the state is docs.aadd_texts, which itself is concurrency safe"; the
  rule is also written into each tool's description for the model ("do not call this tool in parallel with
  itself"); the lock is made anew for each action, so it orders calls within one action only; two races are left
  open in comments ("TODO: eliminate race condition here if agent calls 2+ times in parallel with opposite ...
  values"). Sizes: a time limit per tool call, none by default [all account].
- In the kit: the operations of a round sorted into those that only read (reads, searches, checks that write
  nothing) and those that write (a landing, a rebuild of the map). A rule the kit could follow: readers run
  together, a writer runs alone, and each kind of operation carries its class with the reason for it.
- Law carried: readers together; a writer alone, after the readers in flight. [mine] The time spent under the write
  lock is part of the share s of the record's group 1. Replies in the order of the calls: S3b-26's slot rule again.
- Condition carried: met by v2's shape: workers propose and never write, so all of a worker's operations are
  readers and the landing is the one writer. A wrong "safe" is a race, and the field lists two it has not closed.
  The lock's reach is one action of one agent; between workers it gives nothing, and there the record's group 10
  (an owner for every text before the work; version checks as the guard) is the mechanism.
- Size carried: none.
- Group: 10 (several acting on one state). Also 1 (point 3: no step that every piece passes one at a time, the
  writers excepted).
- Competes with, depends on: S3a-1 (every write checked against the versions read); S3a-6 (declared reach admitted
  by a program); S3a-29 (independent calls run at once); S2-39 (one writer for each item); the record's section 5,
  row 6.
- Opened: account only.

### S3b-44. Results stay in the environment under short keys and the model passes keys; every return carries a status line a program computed
- From: `ACC-AR5` AR5-26 (X-102 `src/aviary/tools/argref.py` 14 to 289), AR5-6 (X-101 `src/paperqa/agents/tools.py`
  27 to 92; `agents/env.py` 247 to 290, 309 to 312), AR5-7 (`agents/tools.py` 109 to 210).
- In the field: a tool's arguments can be "a string key into a refs dict instead of the full object. This can
  prevent LLM-powered tool selections from getting confused by full objects". A result is stored in the state under
  a new short identifier and the model receives only "<key> (<type>): <value>"; a list is stored as one key per
  item; a key that is not in the store is reported back. One state is shared by all tools, and every tool's return
  ends with a computed line: "Status: Paper Count={total} | Relevant Papers={relevant} | Current Evidence={evidence}
  | Current Cost=${cost:.4f}". A repeated search is continued by the environment: per query it keeps how far it has
  paged (`self.previous_searches[search_key] += self.settings.agent.search_count`), and the model is told to repeat
  "a maximum of twice". Law: relevant evidence = contexts with a score above zero. Sizes: an identifier of 8 hex
  characters; a page of 8 [all account].
- In the kit: a worker handles the ids of places, proposals and findings, not their content; the harness keeps the
  content and the cursor; each reply to a worker ends with a status a program computed from the ledger. A rule the
  kit could follow: nothing a program can hold or compute is asked of the worker's window.
- Law carried: [mine, by R1] an object costs the window its key and a short form, not its length, at every later
  request. Status = a function of the state, computed at each return. cursor(query) = cursor(query) + page.
- Condition carried: met by v2's state on the work. Not known: nothing here.
- Size carried: 8 characters a key.
- Group: 8. Also 9 (what a worker is given to see).
- Competes with, depends on: S2-38 (large results passed as a handle); S2-7; S5b-38 (results kept outside the
  window); S3b-18.
- Opened: account only.

### S3b-45. The resources for a task are chosen before the run by one model call over numbered lists, told to err towards including
- From: `ACC-AR3` AR3-27 (X-096 `biomni/agent/a1.py` 898 to 1378; `biomni/utils.py` 807 to 876), AR3-28
  (`biomni/model/retriever.py` 1 to 203; `a1.py` 1646 to 1757).
- In the field: the system prompt lists every tool (name, description, parameters, by module), every data item and
  every library, custom ones first; or, with retrieval on, only those chosen for the query. The choosing is one
  call to the agent's own model with the query and four numbered lists, answered by the indices to keep per list:
  "Be generous in your selection - include resources that might be useful for the task, even if they're not
  explicitly mentioned in the query. It's better to include slightly more resources than to miss potentially useful
  ones." [opened]. The prompt also asks for a numbered checklist plan shown again after each step, and says of tool
  calls: "YOU MUST SAVE THE OUTPUT and PRINT OUT the result ... Otherwise the system will not be able to know what
  has been done" [account]. Conditions: an index past the end of a list is dropped and a list that does not parse
  stays empty; retrieval is on by default; beside it, every know-how document goes into the prompt in full at set-up
  [account]. Sizes: 22 tool modules and about 224 tool entries (the account's count by pattern, not parsed);
  descriptions wrapped at 80 characters, know-how descriptions cut to 200; one choosing call per task [account].
- In the kit: what goes into a worker's prefix out of a large stock (areas, symbols, checks). A rule the kit could
  follow: one cheap request over a numbered list of short descriptions picks what is given in full, leaning towards
  including.
- Law carried: one call; the kept set; a stated lean, on the ground that a miss costs more than an extra. The record
  has the same lean for the over-report of a program's cut (line 1417: "An over-report is safe and a miss is not").
- Condition carried: the record's opening rule of 9 (a) opens a node at a set share of estimated need; here the
  rule is a model's pick. Its error can be measured in the record's way: a registered read of something not given
  is a miss. Not known: the miss share and the over-inclusion at any lean.
- Size carried: none for the kit; the field's stock is 224 entries.
- Group: 9 (a) and 9 (b) (what is loaded). Also `new: locating` (S1's group).
- Competes with, depends on: S5b-25 (precision before recall in what a worker is given: the opposite lean); S3b-41
  (scored chunks, top n); S3b-36 (a lookup on demand); S3a-25.
- Opened: `biomni/model/retriever.py` 28 to 40.

### S3b-46. A model per role, the cheaper one on the map and summary steps; a temperature per kind of run
- From: `ACC-AR5` AR5-20 (X-101 `src/paperqa/settings.py` 603 to 690, 756 to 822); `ACC-AR3` AR3-22 (X-097 `LLM.py` 1
  to 187); `ACC-AR4` AR4-7 (X-098 `src/virtual_lab/constants.py` 49 to 50; `run_meeting.py` 47).
- In the field: one system has three model roles with separate settings: the agent that picks tools, the model that
  writes the answer, the model that summarises and scores each chunk; the embedding model is a fourth. Another
  sends every call through one entry point that routes by the model's name, logs each call with its prompt, its
  reply and both token counts, and sends summarising work to a named older, cheaper model at low temperature. A
  third sets the model per agent and has two named temperatures, one per run. Law: none stated. Sizes: temperatures
  0.01 for summaries, 0.5 by default in the second system; 0.2 "consistent" and 0.8 "creative" in the third; a
  reply limit of 2,000 tokens in the second [all account].
- In the kit: the record's group 6, 1 (b): each kind of work at the least model strength that passes it. The entries
  give the roles three codes separate (choose the next step; write; summarise and score), not a law.
- Law carried: none in numbers.
- Condition carried: met by the repository's routes by kind of job (CLAUDE.md rule 5). Not known: the pass share per
  model and kind of place (Q8), without which the record's cascade cannot be computed.
- Size carried: none.
- Group: 6 (1 (b)).
- Competes with, depends on: S3a-22 (a model per role); S5b-22 (a cheaper worker makes width affordable); the
  record's group 4, point 3 (variants made different on purpose: a higher temperature is one named source of
  difference).
- Opened: account only.

### S3b-47. A time limit on every unit, and what is done at the limit: fail and run again, keep the partial output, answer once from what there is, or kill
- From: `ACC-AR1` AR1-24 (X-093 `G/ds/OutFormatter.scala` 25 to 96; `G/ds/GenomicDataset.scala` 775 to 778);
  `ACC-AR5` AR5-4 (X-101 `src/paperqa/agents/main.py` 155 to 183; `settings.py` 651 to 657).
- In the field: (a) A piped program that exits with an error fails the task: `throw new RuntimeException("Piped
  command %s exited with error code %d."...)`. With a time limit set, a partition that runs past it is destroyed
  and what it has given so far is kept: "If the partition times out, the partial results will be returned, and no
  exception will be logged" [opened]. As the lines stand, the wait after the output has ended is
  `process.waitFor(timeLeft(timeout), ...)` with `timeLeft` = `(timeout * 1000L) - currTime`, where `currTime` is
  the clock's time and not the time elapsed [opened]: the value is negative, so a program that has not yet exited
  at that moment is destroyed and counted as exit code 0. (b) Every run of the literature agent is inside a time
  limit; a timeout gives the status truncated and any other exception the status failed; then, if the run was
  truncated or never called the answer tool, the wrapper calls the answer tool once on the state as it is: "Fail
  over after truncation (too many steps, timeout): just answer" [account]. In the blocks above: a task limit of 30
  minutes followed by a rerun (S3b-10); 600 s on a thread that cannot be stopped cleanly, and in the same system's
  older form a process that is terminated and, one second later, killed (S3b-29, S3b-40); 300 s per call and 600 s
  per cell (S3b-40). Sizes: 500 s by default in (b), "Matches LangChain AgentExecutor.max_execution_time"; none by
  default in (a).
- In the kit: the lap of time of a place (the record's group 2, point 4). The record's rule says what fires at the
  lap (a second start, the first to pass kept); these entries say four things that are done to the first.
- Law carried: at t > L: (fail, run again) or (keep what there is, no error) or (one forced finish on the state as
  it is) or (kill). No law says which; each has a condition.
- Condition carried: "keep what there is" holds where a part of the output is itself a valid, shorter output (the
  field's records are independent); a part of a code change is not (the record's group 7: a failed attempt leaves
  half-made edits). "Answer once from what there is" has a counterpart only where a unit may answer "unsure"
  (S3b-53). A clean kill needs a unit in a process of its own (S3b-40). Not known: L, a multiple of Q13.
- Size carried: the field's limits are 300 s, 500 s, 600 s and 30 minutes, with one second of grace.
- Group: 2 (the lap of time). Also 7 (the way out), and new: running unattended.
- Competes with, depends on: S5b-23 (a cut attempt is dropped, not mended); S2-11 (a second copy of a slow task);
  S3b-25; S3b-23.
- Opened: `G/ds/OutFormatter.scala` 36 to 72; `G/ds/GenomicDataset.scala` 770 to 779.

### S3b-48. How an episode ends: a completion call, a cap on answer attempts after which success is unknown, and a call by which the worker clears all it has gathered
- From: `ACC-AR5` AR5-12 (X-101 `src/paperqa/agents/env.py` 295 to 346; `agents/tools.py` 405 to 440), AR5-13
  (`agents/tools.py` 389 to 402, 691 to 712).
- In the field: an episode is done when a completion call appears among a step's replies. If a cap on answer
  attempts is set and passed, the episode is also done, with success marked unknown: "we cannot determine success
  because we're not calling the complete tool". A reply that is no tool request gets "You must call tools to
  proceed." and the episode goes on. The completion call records the worker's certainty. A further tool empties the
  gathered contexts, "useful when repeatedly failing to answer because the existing evidence may unsuitable for the
  question", "Only invoke this tool when the current evidence is above zero"; it does not remove the documents.
  Sizes: no cap by default; five tools by default (search, gather, answer, reset, complete), the last always placed
  last [all account].
- In the kit: who ends a worker's run, and what a worker may throw away. The entries give three endings with three
  states, and one discard that the worker itself decides.
- Law carried: completed (success stated by the worker); capped (success unknown); truncated (by the caller).
  Reset: gathered context becomes empty, sources stay.
- Condition carried: the record's group 3 has a reset between looks and a discard decided by the harness after one
  or two tries; here the worker decides, and the account shows the session's contexts cleared and says nothing of
  the agent's own list of messages, where the old evidence may still stand [mine]. Not known: whether a model
  resets when it would help.
- Size carried: none.
- Group: 7 (the end of a pass; the way out). Also 3.
- Competes with, depends on: S3a-14 (who may end a run); S3b-47; the record's group 3, point 4. Depends on S3b-44.
- Opened: account only.

### S3b-49. Each task is a fresh environment behind a reset-and-step contract; a failure stays inside its environment; idle ones are closed
- From: `ACC-AR5` AR5-21 (X-102 `src/aviary/env.py` 45 to 159, 358 to 412), AR5-24 (`env.py` 417 to 540), AR5-25
  (`src/aviary/dataset_server.py` 35 to 277; `env_client.py` 33 to 126), AR5-31 (`src/aviary/functional.py` 13 to 85).
- In the field: "An environment is a stateful place where agents use tools and make observations. Tools are housed
  in the environment because they can interact with the environment." A reset returns the first observations and
  the tools; a step takes one action and returns "new observations, instantaneous reward for this action, a flag
  symbolizing if the episode is done, and a flag symbolizing if the episode was truncated". An environment can be
  made from a start function and a list of tools that set reward and done in the state. A dataset hands out a new
  environment per task, in batches of a set size, by split. Served over a network, each environment is kept under
  a fresh identifier with the time of its last use; an exception inside one becomes an error reply with the trace:
  "If an environment fails, we don't want to tear down the whole server"; closing untracks it even if the close
  fails; stale ones are taken out under the lock and closed outside it, "so the cleanup doesn't block other
  endpoints"; on the client's side a timeout or a bad reply becomes a message to the agent and ends the episode.
  Law: stale when `now - last_used > req.last_used`. Sizes: stale after 3,600 s by default; client time limit 300
  s, "None means no timeout, which is not a good default" [all account].
- In the kit: a place as an environment: it holds its state and its tools, and any worker can step it. A rule the
  kit could follow: a new one per place; "done" kept apart from "cut short"; a fault in one never ends the
  dispatcher; one unused for a set time is closed by a program.
- Law carried: step: action to (observations, reward, done, truncated). Stale if now - last_used > A.
- Condition carried: met by v2's state on the work. S5b-17 and S5b-18 carry the paper's side (one interface; the
  worker as a function); the code adds the containment and the reaping.
- Size carried: A = 3,600 s in the field.
- Group: new: one narrow interface between the parts. Also 8, and 5 (partitions against one failure taking the
  rest).
- Competes with, depends on: S5b-17; S5b-18; S3a-53; S5b-29 (a fault stays in its station).
- Opened: account only.

### S3b-50. An index built by a program before the run: a content hash per file, a failure recorded and saved at once, bounded width, commits in batches
- From: `ACC-AR5` AR5-14 (X-101 `src/paperqa/agents/search.py` 260 to 436, 487 to 720; `settings.py` 508 to 602).
- In the field: the source folder is indexed file by file under a semaphore. A file already listed, with an equal
  hash of its body, is skipped. A file whose parsing fails is marked as an error and the index is saved at once,
  "so we 1. can resume the build without rebuilding this file if a separate process_file invocation leads to a
  segfault or crash. 2. don't have deadlock issues after"; such failures are not retried. The commit is left to the
  caller "to allow for batching". Files gone from the folder are removed from the index. Contention for the index's
  lock is retried with random, growing waits. Sizes: 5 files at once; a commit every file by default; up to 1,000
  tries for the lock, each wait at most 60 s; a warning above 999 files; a page limit of 1,280,000 characters, "10X
  larger than a 128k tokens context limit" [all account].
- In the kit: v2's part 1 (the map), built before a round. A rule the kit could follow: per file, skip on an equal
  hash; on a failure mark the file and save; commit every B files.
- Law carried: build(file) unless listed with an equal hash; a failure is a stored state of the file, not a reason
  to stop or to try again; w files at once.
- Condition carried: met; all of it is a program's work. It is the preparation of the record's group 2 made by a
  program (no tokens), which that group says holds in excess.
- Size carried: w = 5, B = 1 in the field.
- Group: 2 (preparation finished before the work). Also `new: invalidation and reuse` (S1's group) and 8.
- Competes with, depends on: S3b-28; S2-28. S3b-31 and S3b-55 depend on it.
- Opened: account only.

### S3b-51. Several sources asked at once for the same facts and merged field by field by fixed rules; stages in order, with a stop as soon as enough is known
- From: `ACC-AR5` AR5-17 (X-101 `src/paperqa/clients/__init__.py` 20 to 263; `src/paperqa/types.py` 1267 to 1343).
- In the field: a document's facts are looked up in stages. Within a stage all providers are asked at the same
  time and their results summed, the sum being a merge field by field: the record with the later date preferred,
  the longer list of authors kept, the larger count kept, lists of sources joined. Stages run in order and stop
  once every field asked for is present. If nothing is found the document is kept as it was. Law: `max(self_value,
  other_value)` for counts and dates; stop when `not all_doc_details.is_hydration_needed(...)`. Sizes: two
  providers and one post-processor by default, five providers with all; a request limit of 10.0 s [all account].
- In the kit: a fact asked of several sources at once (two analysers; the map and a search) and joined by a
  program's rule per field. A rule the kit could follow: where findings are records with fields, the join is a
  fixed function of two records that gives the same result in either order.
- Law carried: merge(a, b) = merge(b, a) field by field (larger, longer, union), so results can be joined in any
  order and at any width: the record's "table plus table" (group 1, point 3). Stop when the need is met.
- Condition carried: met for findings that are records. Broken for findings that are edits of text, which have no
  such per-field rule.
- Size carried: none.
- Group: 1 (point 3, a join with no order). Also 4 (proposers of unlike kinds).
- Competes with, depends on: S3b-6 (the best by score at a position); S3b-38 (a merge by a model); S3b-53 (a
  vote); S3a-12.
- Opened: account only.

### S3b-52. A run is branched by copying its whole environment
- From: `ACC-AR5` AR5-19 (X-101 `src/paperqa/agents/env.py` 208 to 245, 348 to 387).
- In the field: the environment can be copied whole: the state and the settings are copied, the model objects are
  made anew by value and the tools made against them, because "We don't know the side effects of deep copying a
  litellm.Router"; the question is shared, "since we read only". Law: none. Sizes: none [all account].
- In the kit: M variants started from one state of a place. A rule the kit could follow: the state is copied by a
  program and each copy goes its own way; what only reads is shared.
- Law carried: none from the entry. The record's law for this arrangement is C6's coupled form (when the first run
  crosses, "we restart all of the simulations from that intermediate state", lines 526 to 529) [record].
- Condition carried: met: a state kept on the work can be copied; on the platform a fork reads its parent's cached
  prefix (Q4 names forks). Not known: Q5.
- Size carried: [mine, by the record's group 4, point 1] M branches cost M times one cached read of the shared state
  plus one output each.
- Group: 4.
- Competes with, depends on: S3b-38 (branches merged afterwards); S2-18 (rounds restarted from chosen points).
- Opened: account only.

### S3b-53. Grading with a third outcome, "unsure": two measures, a worth for each outcome, and a vote over stored runs
- From: `ACC-AR5` AR5-27 (X-102 `src/aviary/utils.py` 46 to 98, 180 to 256, 319 to 521), AR5-29
  (`packages/labbench/src/aviary/envs/labbench/task.py` 19, 57 to 166).
- In the field: an answer is graded in one of four ways: exact, contained, a model's yes or no, a model's score
  over a maximum. A multiple-choice answer is first matched to an option exactly, else a model is asked for "ONLY
  THE VERBATIM TEXT OF A FIXED OPTION"; the outcome is correct, unsure (the option provided for it) or incorrect.
  Law: "accuracy = (num correct) / (num questions) and precision = (num correct) / ((num questions) - (num
  unsure))". Over stored snapshots of graded runs, grouped by question, the answers are counted and the consensus
  compared with the right answer; runs with no answer can be left out of the vote. Conditions: the options are
  shuffled by a seed and not shuffled again on reload; the counting function is in a package outside the archive;
  the line that decides which snapshots are stored reads, as written, `if transition.done and not
  transition.failed: return`. Sizes: the grading model at temperature 0; a maximum score of 10; the worths of the
  three outcomes are 1.0, 0.1 and -1.0 (S3b-54) [all account].
- In the kit: the record's group 7, point 1 (a worker hands back, named, what it does not do right) needs a place
  for the hand-back in the count. A rule the kit could follow: two measures side by side, places right over all
  places, and places right over places landed.
- Law carried: accuracy = c / N; precision = c / (N - u). In the kit: N places, u handed back, c landed right; 1 -
  precision is the record's e (the share of landed places still wrong). [mine] Under the worths 1 : 0.1 : -1 an
  answer is worth more than "unsure" only when its chance p of being right has p - (1 - p) > 0.1, that is p > 0.55.
- Condition carried: S5b-19 carries the paper's statement that "unsure" has a worth; the code gives the two
  measures and the vote. For the vote the record's condition stands (group 4, point 4: agreement among variants
  counts only where the request fixes one right answer), and S5b-20 has its measured ceiling. Not known: whether a
  model's "unsure" follows its being wrong on code (the record's group 7, last line).
- Size carried: the break-even of 0.55 under the field's worths [mine].
- Group: 7 (point 1). Also 3, and new: measuring the result.
- Competes with, depends on: S5b-19; S5b-20; S3b-47 (the forced answer); S3b-51.
- Opened: account only.

### S3b-54. A check that could not run fails the unit instead of marking it wrong
- From: `ACC-AR5` AR5-28 (X-102 `packages/labbench/src/aviary/envs/labbench/env.py` 37 to 159).
- In the field: the worth of an episode is given at its end, zeros before. If the grading itself fails (the
  account's example: the grading service is down), the exception is not suppressed: marking the run incorrect "can
  negatively reward what otherwise was a good trajectory ... We don't want 'bad' offline data"; letting it raise
  "leads to the trajectory failing, and removes it from the learnable pool. This is the only safe default
  behavior". Law: returns are zeros and then the final worth. Sizes: worths `{"correct": 1.0, "unsure": 0.1,
  "incorrect": -1.0}`; discount 1.0 [all account].
- In the kit: a place whose check did not run is neither passed nor failed. A rule the kit could follow: it is void,
  goes back to the queue, and is counted in neither the pass share nor the fault share.
- Law carried: a check has three outcomes, pass, fail and did-not-run, and the third is never turned into either of
  the others.
- Condition carried: met: the kit's checks are programs whose exit says which of the three it was. Of the same
  family in the record: a layer that has not fired is taken as dead until tested (group 3, point 6).
- Size carried: none.
- Group: 3 (point 6). Also new: measuring the result.
- Competes with, depends on: S2-14; S3b-28 (work that ended on a failure of a resource never serves for reuse);
  S3b-23.
- Opened: account only.

### S3b-55. Preconditions checked by a program before any start
- From: `ACC-AR1` AR1-17 (X-094 `S/tools/QualityEncoding.java` 18 to 52; `S/utils/SAMRecordIterator.java` 47 to 98);
  `ACC-AR4` AR4-11 (X-098 `src/virtual_lab/run_meeting.py` 70 to 86); `ACC-AR5` AR5-30 (X-102
  `packages/labbench/src/aviary/envs/labbench/env.py` 81 to 128).
- In the field: (a) Before any call a meeting's shape is checked (a lead, at least one member, no duplicates, the
  lead not a member) and anything else raises; "these are the only checks the meeting engine makes. Outputs are not
  checked". (b) A task that names its sources is checked against the index's list of files before the run, and a
  task whose sources are missing raises with the question named; an empty list only warns. (c) Each piece's task
  guesses the encoding of its input from its first record (a value above 60 means the old encoding and every record
  is shifted by 31) and stops hard on a value that falls below zero; the guess rests on one record per piece, and
  an exception raised later in the piece "is logged and ends the iteration". In the blocks above: required files
  are checked before the job and the run stops with the list of those missing (S3b-11); a job refuses to start on
  an existing output (S3b-12); what cannot be submitted is refused before its record is stored (S3b-18). Sizes: 60
  and 31 [all account].
- In the kit: the record's group 8, point 4: every start is a start-up, and a program checks every precondition
  before it. The entries add cases and one weak form.
- Law carried: every input of a unit is checked before its first request, so a failed precondition costs no tokens.
  The weak form: a property guessed from the first item, with a hard stop only on an impossible value; what it
  cannot see is a wrong guess that never produces an impossible value.
- Condition carried: met: the preconditions of a place (its text exists at the version read, its checks exist, its
  prefix is live) are facts a program holds.
- Size carried: none.
- Group: 8 (point 4). Also new: enforcement outside the model.
- Competes with, depends on: S2-13 (errors raised at the earliest stage a program can see them); S3b-50; S3b-20.
- Opened: account only.

### S3b-56. Every call is counted when it is made, before its result is judged, and failed tries stay in the count; what a shared transcript costs
- From: `ACC-AR4` AR4-9 (X-098 `src/virtual_lab/utils.py` 161 to 296; `run_meeting.py` 245 to 257; `constants.py` 5
  to 47); `ACC-AR5` AR5-6 (X-101 `src/paperqa/agents/env.py` 309 to 312; `agents/tools.py` 83 to 88).
- In the field: after a meeting the tokens are counted again from the saved transcript: for each turn the input is
  the tokens of every earlier turn and the output the tokens of that turn; the longest single call is kept; the
  cost is input times its price plus output times its price. Conditions: it is an estimate with one tokenizer, not
  read from the service's reply; it leaves out the agents' system messages; it prices the whole meeting at the
  lead's model ("TODO: handle different models for different agents"). The account's reader adds: since each agent
  receives the whole earlier transcript, the input over a meeting grows with the square of its turns. In another
  system each action is recorded before it is checked, "so the cost gets recorded even if the action was the wrong
  type", and a failed attempt's usage is kept "so we can cost track across retries" (S3b-42); a third logs every
  call with its prompt and reply counts (S3b-46). Sizes: prices per token by model in a table dated in the code; 4
  epochs as a default for another cost [all account].
- In the kit: the measurements behind the record's Q6 and Q7. A rule the kit could follow: a call is added to the
  count at the moment it is made, whatever becomes of its reply, and a place's cost holds every try at it.
- Law carried: input(turn t) = the sum of the lengths of turns before t; over T turns of equal length l the input
  is l x T(T - 1) / 2. It is S3b-29's law with w0 = 0.
- Condition carried: the kit can do better than the field at one point: the reply's own usage figures give the
  tokens by kind (fresh, written to the cache, read from it, output), which an estimate from the transcript cannot.
  The repository's own note says such estimates run low and that counting is per message id.
- Size carried: [mine, for illustration] the 13 calls of S3b-37, each adding a prompt and a reply of 1 K together:
  1 K x 13 x 12 / 2 = 78 K of input beyond the openings; at 50 calls 1.2 M.
- Group: new: measuring the result. It is R1 of the record's section 2.2.
- Competes with, depends on: S3a-28 (tokens counted by kind, by model, at three levels); S3a-54; S3b-9.
- Opened: account only.

---

## Part 5. The five lists

### (a) Entries not carried, with the reason

Eight entries of the 127.

1. **Records of a system's own trials, with no arrangement of work in them** (2): AR3-7 (a justification stored with
   every choice and sorted into fixed kinds), AR3-8 (five attempts per model and target, each graded on five steps).
   Their figures are in list (b); list (e), item 1, says what a count over the same files on disk would give.
2. **The scoring of a system's own benchmark, and a baseline for it** (3): AR3-20 (the share of a stored hit list
   found; as the code stands every trial reads the same file), AR3-21 (a baseline without a model, grown round by
   round from an outside lookup), AR3-32 (exact match per kind of task, 0 or 1). They say how those authors measured
   themselves on their own task and hold no mechanism for many pieces of work at once.
3. **Code that is present and does not run in the system's loop** (2): AR3-17 (a table of fifteen tools and its
   parser, carried over from a general agent; the loop parses one section only and uses two of the tools), AR3-19
   (a nested loop for a subtask and three memory functions; the calls are commented out or sit in a string, and one
   refers to a name defined nowhere). A mechanism that never ran in its field has no law or size to carry.
4. **A store with no law** (1): AR5-16 (every answer added to a second searchable index). The entry gives no rule
   for what is kept, how it is read back into a run, or any size.

Left out of entries that are carried (not counted above): the comparisons with another toolkit and the storage
shares in S3b-17's second source (list (b)); the domain content of that source's three stages, which S5b-6 and S5b-7
carry from the thesis; the two items the workflow engine's account lists as "also seen and not written".

Never written, so not carried by anyone (not entries): the third system announced in `ACC-AR5`'s table
(aizynthfinder, X-104), for which the account holds no entry; two of the three systems of `ACC-AR4` (chemcrow,
robin), and for its first system everything outside the core library (the notebooks, the scripts and some 1,600
saved discussions), so that how its meetings are composed into a run, in parallel or not, is unknown; in `ACC-AR1`,
703 of the 721 members of the adam archive, among them the code of its three preparation stages and its
partitioners; in `ACC-AR2`, the members its head lists as not read (the daemon client, the execution manager, the
outline and state machine of work chains, most of the static-graph package); in `ACC-AR3`, the domain tool modules
of its third system. Two packages that the literature system and the agent framework import (`lmi`, `ldp`) are not
in their archives, so the bounded gather, the trained agents and the counting of the vote were not readable.

### (b) Plain facts and limits that are not mechanisms

| fact | value | place |
|---|---|---|
| memory needs by kind of job in the first genome system | 2 GB (application master), 4 GB (join), 6 GB, 10 GB, 16 GB, 32 GB | AR1-2, `S/HalvadeResourceManager.java` 35 to 50 |
| the documentation's node | 128 GB, 24 cores (48 threads) | AR1-2, `D/hadoop.rst` 146 to 173 |
| second phase held until this share of the first is done | 0.99 | `S/HalvadeResourceManager.java` 118 [opened] |
| share of a container given to the task's own process | 40 % (80 % in the joining job) | same, 111 to 115 [opened] |
| task time limit set in the documentation | 30 minutes | AR1-12, `D/hadoop.rst` 136 to 143 |
| size of an input part; of a block | 60,000,000 bytes; 50,000 lines | AR1-10 |
| default reference size and item length | 3,088,286,401; 151 | AR1-10 |
| poll of a node's lock; buffer of the check | 1,000 ms; 512 MB | AR1-13 |
| constants declared and used nowhere | `RETRIES = 3`; `MIN_THRESHOLD = 1.25`; `REDUCE_TASKS_FACTOR = 1.68 * 15` | AR1-12, AR1-4, AR1-3 |
| scaling test of the second genome system | 1 to 32 executors, 32 threads and 200 GB each | `Doc/benchmarks/algorithms.rst` 9 to 14 [opened] |
| its comparison with another toolkit (not a reason for any form, rule 9) | 1.4 and 1.1 times on two stages | AR1-28 |
| its storage against three other formats | 20 % smaller; 43 % for a reference-compressed one; text about 10 % smaller for one kind | AR1-28 |
| workflow engine: workers; slots per worker; recursion limit | 1; 200; 3,000 | AR2-1, AR2-3 |
| its poll interval for a waiting parent | 60 s (0.0 on a test profile) | AR2-1, AR2-15 |
| its task message lifetime; reply lifetimes; fetch and task time limits | 7 days; 66 s and 60 s; 5.0 s and 10 s | AR2-3 |
| heartbeats of its two brokers | 600 s; 2.0 s with a timeout of 6.0 s | AR2-3, AR2-6 |
| its retry of a remote operation | first wait 20 s, 5 attempts (function defaults 10.0 s, 5) | AR2-11; `engine/utils.py` 243 to 244 [opened] |
| wait before a remote connection is opened; least polling interval | 15.0 s (0.0 local); 10.0 s | AR2-12, AR2-13 |
| cap of the restart wrapper; its exit codes | 5; 301, 302, 401, 402 | AR2-17 |
| exit codes that bar a result from reuse | 100, 110, 120, 131, 140, 150, 160 | AR2-19 |
| reuse by default | off | AR2-20 |
| first agent system: step cap; recorded runs | 10; 184, 235 and 228 runs of 42 messages | AR3-1, AR3-4 |
| its closed lists | 12, 8 and 4 options; 4, 30 and 3 | AR3-4 |
| its graded attempts (7 targets, 5 attempts, 7 models) | grades 1 to 5: 61, 36, 41, 29, 70; 7 blank | AR3-8 |
| its justifications sorted into kinds | 113 rows, 8 kinds; "All options are suitable" alone in 17 | AR3-7 |
| second agent system: rounds, batch, pool | 6 and 32 by default (5 and 128 as run); 18,939 | AR3-9 |
| its size past which results are summarised; its tries to fill a batch | 1,500 rows; 20 | AR3-11, AR3-12 |
| its wait on a refused outside request | 10 s, repeated without limit | AR3-15 |
| third agent system: step limits; time limit; cap on returned text | 500 (50 in the older form); 600 s; 10,000 characters | AR3-24, AR3-33, AR3-26 |
| its stock of tools; tries for a parsable tool description | 22 modules, about 224 entries (a count by pattern); 7 | AR3-27, AR3-29 |
| its reading chunks | 4,000 characters, 400 of overlap | AR3-34 |
| the meeting library's two temperatures | 0.2 and 0.8 | AR4-7 |
| its price table, dated 30 December 2025 in the code | output priced at 8 times input for each of the three models the account quotes (14 / 1.75, 168 / 21, 0.4 / 0.05) [mine] | AR4-9, `constants.py` 5 to 30 |
| its search tool | 3 sources by default; twice that asked for | AR4-8 |
| literature system: run time limit; step cap | 500 s; none by default | AR5-4, AR5-3 |
| its retrieval and answer settings | 8 a page; 10 chunks; 4 calls at once; top 1 shown to the agent; 5 sources; cutoff 1; chunks of 5,000 characters, 250 of overlap | AR5-7, AR5-8, AR5-11 |
| its index build | 5 files at once; commit every file; 1,000 tries for the lock, waits up to 60 s; warning above 999 files; page limit 1,280,000 characters | AR5-14 |
| its metadata lookups | time limit 10.0 s; 10 at once in bulk | AR5-17 |
| agent framework: idle environments closed after; client time limit | 3,600 s; 300.0 s | AR5-25 |
| its code-running environment | 300.0 s a call, 600 a cell; 3,000 characters returned | AR5-32 |
| its worths of the three outcomes; default grading model | 1.0, 0.1, -1.0; a small model at temperature 0 | AR5-28, AR5-27 |

### (c) Statements of `TRANSFER.md` that these accounts contradict or sharpen

| # | lines of the record | what the record says | what the code shows | block |
|---|---|---|---|---|
| 1 | 273 to 275 | pieces outnumber workers: "1,552 and 1,261 tasks for 59 or 64 workers (C2)" | sharpened. The live rule is 1.845 pieces per second-phase slot with a floor of 26 (108 at 59 slots). 1,261 is what a rule left in comments gives, by the amount of data: 50 x 1.68 x 15 = 1,260. The first phase's count is the number of 60 MB files | S3b-1, S3b-8 |
| 2 | 273 to 274 | "The cut is by a fixed rule into equal pieces with fixed borders" | sharpened. One code holds three cuts: by length with small units packed (a packed piece closes at a fifth of a full one), by counted load, and with borders moved into the gaps between coupled units; and a hand-out heaviest first | S3b-2, S3b-3, S3b-4 |
| 3 | 266 to 272 | three devices for items at a border; a double "assigned by position alone" | sharpened. Two more forms in code: duplicate to every piece touched and keep the highest score at a position (with the loss the code's reader names); flank, then trim each output to its own stretch | S3b-6 |
| 4 | 374 to 377; 1224 to 1226 | state set up once in a worker that stays | sharpened with a size and a procedure: 32 GB to 6 GB per task; a lock, a check before reuse, a file that says which input is loaded; the failure left by stale locks | S3b-11 |
| 5 | 1161 to 1164 | stages "cannot be performed in parallel, but the operations inside each stage are data parallel" | sharpened. One stage does not scale linearly: sending a table of several gigabytes to every node is a serial step of several minutes | S3b-17 |
| 6 | 1153 to 1155 | many small single instances beat one large multithreaded one | sharpened. At the tail of a phase the same code turns the other way: the last tasks take more threads | S3b-15 |
| 7 | 1230 to 1233 | "a parent waits by events, not polling; a lost worker's task is queued again after two missed heartbeats; retries with doubling waits, then a pause" | contradicted in part. The code waits by event and by a poll every 60 s as a fail-safe; the two missed heartbeats are the broker's rule, the code sets an interval (600 s; 2 s and 6 s in its second broker). Sharpened: 20 s x 2^(N - 1), 5 attempts, 300 s to the pause; failures that are not passing skip the waits | S3b-26, S3b-19, S3b-23 |
| 8 | 712; 741 to 742; 1222 to 1223 | reuse keyed on exact command and inputs; "It cannot tell that an earlier output was changed afterwards" | sharpened. What is left out of the key; which finished work may serve (seven exit codes bar it); stored hashes are recomputed to tell a changed container; reuse is off by default | S3b-28 |
| 9 | 1142 to 1143 (with the old account's line 116: "A second model, the critic") | one agent choosing batches over rounds, with a critic | contradicted. The critic is called with the proposer's own model and is off by default. Sharpened: results cross a round and replies do not | S3b-35, S3b-32 |
| 10 | 472 to 476; 1301 | what makes a look by a model independent; "never a gate" against "a layer" | sharpened. In three published codes the critic is the same model on the same record, mends or overwrites instead of discarding, and is off by default; none meets the record's conditions | S3b-35 |
| 11 | 220 to 223 | R1: a worker of n requests pays the sum of its windows | sharpened with the form n x w0 + a x n(n - 1) / 2. The published loops bound n alone (10, 50, 500); a meeting's input grows with the square of its turns | S3b-29, S3b-56 |
| 12 | 390 to 394 | a second start fires when the first has not delivered within the lap | sharpened on the other side: four things done to the first attempt at the limit, each with its condition; the fields' limits are 300 to 600 s and 30 minutes | S3b-47 |
| 13 | 477 to 483 | one or two tries at a check, then discard | sharpened. The codes keep separate counters: tries at the form of a reply (2, 5, 7, 20), tries at a passing failure (5, with doubling waits), restarts through handlers (5); a failure no handler knows gets none by default | S3b-30, S3b-23, S3b-27 |
| 14 | 395 to 396; 1294 | the set of places closed while a round runs; "once and only once" by closure or by leases | supported with the code's own reason (two builders race), and a third way beside the two: every start reads the record first | S3b-31, S3b-20 |
| 15 | 1139 to 1141 | where a model's steps come out the same every time they are a program | supported: a second system ships the fixed order as one of its three kinds of agent | S3b-31 |
| 16 | 790 to 791; 820 to 821 | a worker hands back what it does not do right; "Whether a model can tell ... is not known" | sharpened. One code has the harness do the sorting (keep the valid part, ask for the remainder); another gives the hand-back a worth (1 : 0.1 : -1, break-even at 0.55) | S3b-34, S3b-53 |
| 17 | 898 to 902 | a rule opens a node when the chance that its inside is needed passes a set share | sharpened. Two forms in code: one model call told to lean towards including; a scored map with the top n above a cutoff, and no call when nothing scores | S3b-45, S3b-41 |
| 18 | 1158 to 1160 | in one system's code "a rename is the only exclusion"; a holder silent for 300 s is dead | sharpened. A second code builds a whole queue on the rename, with two folders and recovery at start; 6 s to notice a lost holder | S3b-19 |
| 19 | 716 to 724 | every request ordered from the most shared text to the least | sharpened by a counter-example in code (persona first, shared transcript after) and by a condition: results put together in the order of the calls, not of finishing, keep the text equal | S3b-37, S3b-26, S3b-43 |

### (d) New places where two mechanisms compete

Nothing is decided here; the last column says what would settle each.

| # | the place | the mechanisms | what would settle it |
|---|---|---|---|
| 1 | an item at a border | a piece of its own for what spans (the record's C1) · sent to both sides, one finding kept per position by score (S3b-6 a) · sent as flank, each output trimmed to its own stretch (S3b-6 b) · the border moved into a gap so that nothing spans (S3b-4) | the share of a job's items that touch two pieces at a given cut, and whether two pieces' findings on one item can be compared by a program |
| 2 | how many pieces | by the slots, 1.845 a slot with a floor (S3b-1) · by the amount of work (the commented rule of S3b-1) · twice the cores (the record's C1) | the spread of times per piece: the wider it is, the more pieces per slot balance it; and the set-up paid per piece (S3b-8) |
| 3 | where the cut falls | by length (S3b-2) · by counted load (S3b-3) · by coupled units (S3b-4) | how well a count a program has before the round foretells a place's time |
| 4 | the second attempt at a failed unit | the same again (a framework's default) · a lighter path by attempt number (S3b-10) · more of the resource (S2-31) · only if a handler knows the failure (S3b-27) · once more with the failure shown, for a fault of form (S3b-42) · discard (the record's group 3, point 4) | failures counted by kind: of form, of a resource, of rightness, passing ones; each mechanism answers one kind |
| 5 | the first attempt at its time limit | fail and run again · keep what there is · one forced answer from the state as it is · kill (S3b-47) · pause with the state (S3b-23) | whether a part of the unit's output is itself valid, and whether the unit may answer "unsure" |
| 6 | what all pieces need | sent whole to all, at the price of a serial step (S3b-17) · the second list cut to the pieces' bounds (S3b-16) · found in a first pass and built into the shared input (S3b-12) | its size against the root of the prefix, and how unevenly it is used across pieces |
| 7 | how a parent learns that a child has ended | event only (the record, line 1232) · event and a slow poll (S3b-26) · one batched reading per least interval (S3b-24) | who waits: a program's poll costs nothing, a session's costs a window each time |
| 8 | once and only once | the set of places closed during a round (the record's group 2, point 5) · every start reads the record first (S3b-20) · leases and generations (v2) | whether more than one dispatcher can hold a job at a time |
| 9 | what crosses from one round to the next | results only, the prompt rebuilt (S3b-32) · the whole transcript (S3b-29) · a summary in fixed sections (S3b-38) · summaries past a size (S3b-33) | the record's test of group 8, point 2: short workers through the record against one long worker, at several lengths |
| 10 | who orders the steps | the harness, in a fixed order (S3b-31) · the model, step by step (S3b-29) | the share of places whose steps differ from the fixed order when a model is left to choose |
| 11 | joining several results on one thing | the highest score at a position (S3b-6) · a fixed rule per field (S3b-51) · a model that merges the best parts (S3b-38) · a vote (S3b-53) · one kept by a check, the rest held as spares (the record's group 4) | whether the result is a record with fields, a text, or something a check can run on |
| 12 | several tool calls of one worker | one a message (S3b-29) · several at once under a reader-writer lock (S3b-43) · several written as one piece of code (S3b-29) | requests per landed place under each (Q7) |
| 13 | what a worker is given out of a large stock | everything listed · one pick told to lean towards including (S3b-45) · scored chunks, the top n (S3b-41) · precision first (S5b-25) · a lookup on demand through a slot in the reply (S3b-36) | reads of what was not given against tokens given and never read, at each setting |
| 14 | free slots at the tail of a round | more capacity to the tasks still running (S3b-15) · a second start by the lap of time (the record's group 2) | whether free slots are free tokens (Q3, R3) |
| 15 | a critic of the same model on the same record (S3b-35) against the record's independent, proof-tested layer | as the record's section 5, row 10 | its miss share on planted faults, against that of a look in a clean window |

### (e) What would have to be measured, cheapest first

1. **Counts over files already on disk, with no request sent.** In the first agent system's recorded logs: the
   share of replies rejected for form or for a value outside its list, by model and by position of the turn in the
   run (does it rise as the transcript grows?); in its graded attempts: how far the five grades of one model on one
   target agree. Both are figures for other models and another task; they give shapes for Q8 and Q9, not sizes.
2. **Counts over a repository's map, by a program.** The sizes of the pieces that the three cuts of S3b-2 to S3b-4
   give on a real repository; the number of items that touch two pieces at each cut (S3b-6); the number of natural
   units larger than one piece (the floor of S3b-1); the share of items that belong to many places (S3b-16).
3. **Counts over this repository's own session transcripts.** The share of tool calls that only read against those
   that write (the time under the write lock of S3b-43); requests per finished piece of work for the loop form
   (S3b-29's n and a).
4. **Whether several first requests on one new prefix at once each pay a write, and after what wait a second
   request reads what the first wrote** (the D of S3b-24; the record's Q5 and its test step 1).
5. **The share of replies that pass a program's check of form and lists, per model, on the kit's own reply form**
   (S3b-30's f): single requests.
6. **The time of one request for a place of each kind** (Q13): it sizes the time limit of S3b-47 and the stop time
   of S3b-23.
7. **Failures counted by kind on real places** (of form, of a resource, of rightness, passing ones): list (d), row
   4.
8. **Reads of what was not given, and tokens given and never read**, for a pick that leans towards including, for
   the top n of a scored map at n = 1 and n = 5, and for a lookup through a slot (S3b-45, S3b-41, S3b-36; the
   record's measurement 14).
9. **Whether a second attempt on a lighter path passes where the first failed for want of a resource** (S3b-10).
10. **A worker's "unsure" against its being wrong**, per kind of place: without it the break-even of S3b-53 cannot
    be used.
11. **The miss share of a critic of the same model on the same record, on planted faults**, beside a look in a
    clean window (S3b-35; the record's measurement 10).
12. **Short workers through a results-only record against one long worker** (S3b-32; the record's measurement 13).
