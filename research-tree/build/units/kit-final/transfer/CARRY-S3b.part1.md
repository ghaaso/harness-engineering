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

