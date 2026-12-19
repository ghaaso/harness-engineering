# Account AR1: two parallel genome-analysis systems, read in their source archives (step 2, 10 December 2026)

Reader AR1. Field: published, engineered systems (existing account `research-tree/build/units/kit-redo/FIELD-PUBLISHED-SYSTEMS.md`).
Archives under `C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\published-systems\repos\`, read member by
member with `unzip -p` (never unpacked). A place is `member, lines a to b` of that member as printed by `unzip -p | cat -n`.
Read: where each system cuts the work, hands it to workers, retries, checks and joins. Not read: bundled third-party
jars and sources, build files, tests, data. Nothing of laboratory or biological procedure is written; tool names
appear only as the names of the external programs the systems call. Nothing is carried over to the kit.

The existing account holds C2 for the Halvade paper (`FIELD-PUBLISHED-SYSTEMS.md` lines 258 to 299) and C4 for the
ADAM report and paper (lines 370 to 484). Entries below keep C2's and C4's names where they extend them and say where
the code differs from what the account says.

## The packet

| id | key | members in the archive | members and lines read | entries |
|---|---|---|---|---|
| X-093 | adam | 721 members (unzip -Z1): Scala and Java sources in nine modules, tests, test data, documentation, scripts | in part: 18 members (about 2,500 lines), listed under the heading below; stopped at the window line | 6 |
| X-094 | halvade | 187 members (unzip -Z1): 57 Java sources of the system, 20 of its upload tool, 5 bundled third-party bzip2 sources, 32 bundled jars, documentation (11 pages and their build files), 3 scripts, build and IDE files | 55 members: 50 whole (6,796 lines), 5 in part (2,575 lines, about 1,200 of them read line by line); listed under the heading below | 22 |

---

## X-094 halvade (biointec/halvade, master)

Path prefixes used in places: `S/` = `halvade-master/halvade/src/be/ugent/intec/halvade/`; `U/` =
`halvade-master/halvade_upload_tool/src/be/ugent/intec/halvade/uploader/`; `D/` = `halvade-master/docs/source/contents/`.

Members read whole: `S/Halvade.java` (51), `S/MapReduceRunner.java` (330), `S/HalvadeResourceManager.java` (144),
`S/utils/ChromosomeSplitter.java` (632), `S/hadoop/datatypes/ChromosomeRegion.java` (96), `S/hadoop/datatypes/GenomeSJ.java`
(88), the six members of `S/hadoop/partitioners/` (five comparators and the partitioner, 229), `S/hadoop/mapreduce/HalvadeTextInputFormat.java`
(24), `HalvadeMapper.java` (125), `BWAMemMapper.java` (51), `AlignedBamMapper.java` (58), `HalvadeReducer.java` (278),
`GATKReducer.java` (386), `DnaGATKReducer.java` (83), `RnaGATKReducer.java` (96), `StarAlignPassXMapper.java` (108),
`RebuildStarGenomeReducer.java` (223), `VCFCombineMapper.java` (37), `VCFCombineReducer.java` (110), `HalvadeCounters.java`
(69); `S/tools/AlignerInstance.java` (187), `BWAMemInstance.java` (123), `ProcessException.java` (55), `QualityEncoding.java`
(52), `GATKTools.java` (484, the tools' example comments passed over); `S/utils/ProcessBuilderWrapper.java` (179),
`SAMStreamHandler.java` (111), `HalvadeFileLock.java` (78), `HalvadeFileUtils.java` (490), `HalvadeFileConstants.java` (49),
`SAMRecordIterator.java` (113), `ChromosomeRange.java` (118); `U/HalvadeUploader.java` (388), `U/BaseInterleaveFiles.java`
(115), `U/HDFSInterleaveFiles.java` (90), `U/input/FileReaderFactory.java` (142), `U/input/ReadBlock.java` (95),
`U/input/BaseFileReader.java` (100), `U/input/PairedFastQReader.java` (63); `D/introduction.rst` (14), `D/preprocessing.rst`
(61), `D/run.rst` (104), `D/options.rst` (69), `D/troubleshooting.rst` (26), `D/hadoop.rst` (272).
Read in part: `S/HalvadeOptions.java` (968: lines 1 to 400 and 661 to 968 whole; 400 to 660, the option builders, by
their description lines); `S/utils/HalvadeConf.java` (667: lines 270 to 405, the task-count and dictionary functions;
the rest is getters and setters, scanned by name); `S/tools/PreprocessingTools.java` (403: lines 35 to 260 whole, 260 to
403 by method names); `S/tools/STARInstance.java` (294: lines 59 to 186 whole, the rest by method names);
`S/tools/BWAAlnInstance.java` (243: scanned for its start, close and thread logic).
Not read: `S/utils/CommandGenerator.java` (523, the command lines of the external tools), the Bowtie2 and Cushaw2
mappers and instances, `DummyAlignerInstance`, `BamMergeReducer`, `CountReadsReducer`, the two HTSeq combine classes,
`Logger`, `Timer`, `StreamGobbler`, the AWS upload classes, the upload tool's BAM re-preparation job (`U/mapreduce/`),
`scripts/runHalvade.py` (148, the launcher), `scripts/example.config`, `D/installation.rst`, `D/references.rst`,
`D/samples.rst`, `D/upload.rst`, `README.md`, `docs/source/conf.py`; bundled jars and bzip2 sources (third party).

## AR1-1. The run is a chain of whole jobs, each a barrier, with a success marker that lets a finished pass be skipped (X-094 halvade)
- What it is: the driver runs one cluster job after another and waits for each (`job.waitForCompletion(true)`). DNA:
  one align-and-call job, then a combine job. RNA: a first pass job, then the align-and-call job, then the combine
  job. A failed job ends the run (`System.exit(-1)` after pass 1, `System.exit(-2)` after the main job). A job refuses
  to start if its output directory exists ("Please remove this directory before trying again"), except pass 1: if its
  output directory holds `_SUCCESS`, pass 1 is skipped ("pass1 genome already created, skipping pass 1").
- Law: `int ret = job.waitForCompletion(true) ? 0 : 1;` (`S/MapReduceRunner.java` line 281); `skipPass1 =
  outFs.exists(new Path(tmpOutDir + "/_SUCCESS"));` (line 141).
- Sizes: none stated.
- Conditions: the combine job runs only when not a dry run, not merge-bam and not count-only (lines 93 to 98). A dry
  run computes the task sizes and regions and returns before any job runs (lines 276 to 277; `D/options.rst` line 36).
- Cannot do: no restart inside the main job is coded; only pass 1 has a skip marker. An existing output directory of
  any other job stops the run.
- Depends on: AR1-2 (resources are set per job), AR1-15 (the RNA pass).
- Place: `S/MapReduceRunner.java`, lines 63 to 103 (run), 137 to 167 (pass 1 skip), 182 to 187 and 246 to 251 (output
  refusal), 275 to 285 (timed job).

## AR1-2. Container sizes and counts are computed from a fixed memory table per job type and the node's cores and memory (X-094 halvade)
- What it is: the user gives nodes, cores per node and memory per node. Each job type has a memory need for a map and
  for a reduce container. The number of containers per node is the smaller of the cores and memory divided by the
  container's memory; the threads per container are the cores divided by the containers; an odd thread count above 1
  is raised by one and the container count recomputed. The heap given to the task's own JVM is 40 % of the container
  (80 % for the combine job), the rest being left to the external programs it starts. Reduce tasks start only when
  99 % of map tasks are done.
- Law: `opt.mapContainersPerNode = Math.min(tmpvcores, Math.max(tmpmem / mmem,1));` (line 78);
  `opt.reducerContainersPerNode = ... Math.min(tmpvcores, Math.max(tmpmem / rmem, 1));` (line 80);
  `opt.mthreads = Math.max(1, tmpvcores/opt.mapContainersPerNode);` (line 83); `opt.maps =
  Math.max(1,opt.nodes*opt.mapContainersPerNode);` (line 95); `"mapreduce.job.reduce.slowstart.completedmaps", "0.99"`
  (line 118); `"-Xmx" + (int)(0.4*rmem) + "m"` (line 111, with the comment "warning this is a test!! it will use too
  much memory if the memory check isnt disabled!!"). With simultaneous multithreading the thread counts are doubled
  (lines 85 to 88). A container larger than the node's memory stops the job: "Not enough memory available on system"
  (line 76).
- Sizes: application master 2 GB and 1 core (lines 35 to 36); aligner map 10 GB; full STAR reference 32 GB; second-pass
  STAR 10 GB; shared-memory STAR map 6 GB "if memory check is disabled"; reference reduce 6 GB ("4g for hg fasta + java
  process + some spare"); elPrep reduce 16 GB ("16g for hg for 50x coverage"); combine 4 GB (lines 37 to 50); comment
  "gatk 2-4gb per thread!" (line 43). The RNA pass-1 reduce gets 2 containers per node and half the node's cores "not
  full for if multiple instances are running" (lines 80, 89 to 90). Example cluster in the documentation: nodes of
  128 GB and 24 cores, vcores set to 48 with hyperthreading (`D/hadoop.rst` lines 146 to 173).
- Conditions: the user may override map and reduce memory and containers per node (`--mapmem`, `--redmem`, `--mpn`,
  `--rpn`; `D/options.rst` lines 45, 47, 52, 56). The shared-memory figure applies only when the cluster's physical
  memory check is off (line 63).
- Cannot do: the table is fixed per job type; the code does not measure a task's real memory.
- Depends on: AR1-3 (the reduce count uses the containers per node).
- Place: `S/HalvadeResourceManager.java`, lines 28 to 127.

## AR1-3. Tasks far outnumber workers: the number of regions is computed from the reduce slots, with a floor (X-094 halvade)
- What it is: the account's C2 item 2 gives the paper's counts. In the code the requested number of reduce tasks is a
  fixed multiple of the reduce slots in the cluster; it has a floor of 26 "so at least all big chromosomes have one
  reduce task". The genome is cut for that number; if the cutting yields more regions than requested, the target is
  lowered by 5 % and the cut redone until it does not. The final number of reduce tasks is the number of regions made.
- Law: `reduces = (int) (1.845 * nodes * reducerContainersPerNode);` (`S/HalvadeOptions.java` line 245); `if (reduces
  < 26) { reduces = 26; }` (lines 249 to 251); `double factor = 0.95; ... while (tmpReduces > reduces) { ... tmpReduces
  = splitter.getRegionCount(); factoredReduces = (int) (factoredReduces * factor); }` (lines 254 to 267). For the RNA
  pass 2: `int reduces = (int) (1.75*opt.nodes*reducerContainersPerNode);` (`S/HalvadeResourceManager.java` line 140).
- Sizes: 1.845 and 1.75 reduce tasks per reduce slot; floor 26; step 0.95. An unused constant `REDUCE_TASKS_FACTOR =
  1.68 * 15` and a commented-out estimate of coverage from input size (`DEFAULT_COVERAGE = 50`, `DEFAULT_COVERAGE_SIZE =
  86`) remain (lines 136 to 138, 237 to 243).
- Conditions: holds when no region file is given; with a gene file or a read-count file the cutter of AR1-5 or AR1-6
  is used inside the same loop (lines 258 to 264).
- Cannot do: the number of map tasks is not computed: it is the number of input files (AR1-10).
- Depends on: AR1-2, AR1-4.
- Place: `S/HalvadeOptions.java`, lines 235 to 274; `S/HalvadeResourceManager.java`, lines 129 to 143.

## AR1-4. The genome is cut into regions of one length; short sequences are packed together (X-094 halvade)
- What it is: the region length is the total length of all reference sequences divided by the requested number of
  reduce tasks. A sequence at least that long is cut into equal parts; sequences shorter than it are packed one after
  another under a shared key until the packed length passes a fifth of a region, then a new key begins. Each region
  has a key; a packed key covers several whole short sequences.
- Law: `regionLength = (int) (genomeLength / reduceCount);` (line 310); `regionsPerChr =
  (int)Math.ceil((double)seqlen / regionLength); ... int regionSize = (seqlen / regionsPerChr + 1);` (lines 489 to 491);
  `if(currentKeySize > regionLength/LT_FACTOR) { currentKey++; ...}` (line 469) with `LT_FACTOR = 5.0` (line 121).
- Sizes: `LT_FACTOR = 5.0`; `MIN_THRESHOLD = 1.25` is declared and not used in the lines read (line 120). The account's
  C2 item 4 gives regions of 2.5 million letters from the paper; in the code the length is not a constant but follows
  from the genome length and the reduce count.
- Conditions: used when neither a gene file nor a read-count file is given (`S/HalvadeOptions.java` line 263).
- Cannot do: the length cut does not see where the data lie; equal lengths of sequence are equal tasks only if the
  data are spread evenly over the sequence.
- Depends on: none.
- Place: `S/utils/ChromosomeSplitter.java`, lines 302 to 313 and 452 to 511.

## AR1-5. Regions cut and ordered by counted load, the largest first (X-094 halvade)
- What it is: when a file of read counts per small window is given, regions are cut by count instead of length: the
  target is the total count divided by the requested reduce count; consecutive windows are added to a region until
  the next would pass the target; a single window above the target becomes a region of its own; a remainder under half
  the target is joined to the previous key. Separately, with the option to reorder only, the length cut of AR1-4 is
  kept and its keys are renumbered by their counted reads, largest first, so that the largest region gets key 0.
- Law: `int avgReadsPerRegion = (int) (readsPerGenome / reduceCount);` (line 391); `if (region.reads >
  avgReadsPerRegion) {` own key (lines 408 to 421); `else if(currentKeySize + region.reads > avgReadsPerRegion)` close
  the region (line 422); `if(currentKeySize < avgReadsPerRegion/2 && currentKey > 0)` use the previous key (line 411).
  Reorder: keys sorted by `return o2.reads - o1.reads;` (line 70) and each region's key set to its rank (lines 571 to
  580).
- Sizes: the threshold for joining a remainder is one half of the average; the comment speaks of "read counts per 10k
  pos" (line 141).
- Conditions: the user gives the count file (`--rpr`) and chooses cutting by count (default) or reordering only
  (`--reorder_regions`) (`S/HalvadeOptions.java` lines 514, 573). The counts come from an earlier run; the option
  `--count` "counts the reads per Halvade region, this is only used for debugging purposes" (`D/options.rst` line 34).
- Cannot do: no count is taken within the run; without the file the cut is by length only.
- Depends on: AR1-4 (the reorder variant), AR1-9 (the partition takes the key modulo the reduce count, so key order is
  the order of hand-out).
- Place: `S/utils/ChromosomeSplitter.java`, lines 142 to 151, 383 to 448, 513 to 586.

## AR1-6. With a gene file, region borders are put in the middle of gaps between genes (X-094 halvade)
- What it is: when a file of gene positions is given, a region is extended gene by gene while it is shorter than the
  region length, or while the next gene starts within 100,000 letters of the region's end; otherwise the region is
  closed halfway into the gap and the next begins after it. The documented purpose: regions that follow "the known
  gene boundaries to avoid counting double" when features are counted per region (`D/options.rst` line 31).
- Law: `if ((currentEnd - currentStart) < regionLength) {extend} else if (start < currentEnd + MIN_GENE_SEPARATION)
  {extend} else { currentEnd = currentEnd + (start - currentEnd) / 2; ... close }` (lines 348 to 362).
- Sizes: `MIN_GENE_SEPARATION = 100000` (line 122).
- Conditions: the gene file is given with `--bed`; the last region of each sequence runs to the sequence's end (lines
  337 to 343, 366 to 369).
- Cannot do: none stated.
- Depends on: AR1-4 (the region length).
- Place: `S/utils/ChromosomeSplitter.java`, lines 315 to 381.

## AR1-7. The cut is computed once by the driver and handed to every worker as one small file (X-094 halvade)
- What it is: the driver writes the list of regions (count, then for each region its sequence name, start, end and
  key) to one file on the shared file system and puts its path in the job's configuration; every map task reads that
  file at start and builds, per sequence, the list of its regions. The reference's sequence dictionary is also put into
  the configuration itself, as numbered name and length entries.
- Law: `dos.writeInt(regions.size()); for(BedRegion region : regions) { dos.writeUTF(region.contig);
  dos.writeInt(region.start); dos.writeInt(region.end); dos.writeInt(region.key); }` (lines 597 to 603); the reader
  `importSplitter` (lines 610 to 631); `splitter = new ChromosomeSplitter(HalvadeConf.getBedRegions(...), ...)`
  (`S/tools/AlignerInstance.java` line 89).
- Sizes: none stated.
- Conditions: the file is named `HalvadeRegions.bed` in the output directory (`S/HalvadeOptions.java` line 269).
- Cannot do: none stated.
- Depends on: AR1-4 to AR1-6.
- Place: `S/utils/ChromosomeSplitter.java`, lines 588 to 631; `S/HalvadeOptions.java`, lines 269 to 273;
  `S/utils/HalvadeConf.java`, lines 361 to 384.

## AR1-8. Boundary items are duplicated, not specially housed: a record goes to every region its ends touch (X-094 halvade)
- What it is: the account's C2 item 3 from the paper. In the code each aligned record is looked up by up to four
  positions (its start and end, its mate's start and an estimated mate end); the set of region keys found is
  deduplicated and the record is written once per key. The mate's end is not known at that point and is estimated as
  its start plus the read length ("is approximation, but is best we can currently do!"). A pair whose two ends lie on
  different sequences is kept, under both keys, unless the user drops such pairs. An unaligned record is counted and
  not sent on.
- Law: `int endpos2 = sam.getMateAlignmentStart() + sam.getReadLength(); // is approximation ...` (`S/utils/
  ChromosomeSplitter.java` line 233); `HashSet<Integer> keys ... keys.removeAll(Collections.singleton(null));` (lines
  234 to 240); `for(Integer key : keys) { ... context.write(writableRegion, writableRecord); count++; }`
  (`S/tools/AlignerInstance.java` lines 125 to 134); the keep condition `!sam.getReadUnmappedFlag() && (read1Ref ==
  read2Ref || keepChrSplitPairs) && (read1Ref >= 0 || read2Ref >= 0)` (lines 112 to 114).
- Sizes: up to four lookup positions per record; the region lookup is a linear scan over the sequence's region list
  that stops after two hits (`ChromosomeSplitter.java` lines 173 to 184).
- Conditions: `--drop` drops pairs on different sequences (`S/HalvadeOptions.java` lines 857 to 859); a sequence name
  missing from the region list raises "chromosome ... not found in reference" (`ChromosomeSplitter.java` lines 220 to
  225). The merge-bam mode sends every record to key 0 (`AlignerInstance.java` lines 119 to 124).
- Cannot do: the join of duplicated findings is in AR1-18; a counter `OUT_OVERLAPPING_READS` is declared and not set
  in the members read (`S/hadoop/mapreduce/HalvadeCounters.java` line 56).
- Depends on: AR1-7.
- Place: `S/utils/ChromosomeSplitter.java`, lines 166 to 251; `S/tools/AlignerInstance.java`, lines 108 to 172.

## AR1-9. The framework's partition, sort and group replace the tools' own sort: one reduce call per region, its records in order (X-094 halvade)
- What it is: the map output key carries the sequence index, the position and the region key. The partitioner sends
  a key to reduce task `region key modulo number of reduce tasks`; the sort orders by region key, then sequence, then
  position; the grouping compares the region key only, so one reduce call receives all the records of one region, in
  order of sequence and position.
- Law: `return key.getReduceNumber() % numReduceTasks;` (`S/hadoop/partitioners/ChrRgPartitioner.java` line 32); sort
  `if(r1.getReduceNumber()== r2.getReduceNumber()) { if(r1.getChromosome() == r2.getChromosome()) return
  r1.getPosition() - r2.getPosition(); else return r1.getChromosome() - r2.getChromosome(); } else return
  r1.getReduceNumber() - r2.getReduceNumber();` with the comment "can have multiple chr in same region -> pairs send to
  multiple regions" (`ChrRgSortComparator.java` lines 38 to 44); grouping `return r1.getReduceNumber() -
  r2.getReduceNumber();` (`ChrRgGroupingComparator.java` line 37).
- Sizes: the key is three 4-byte integers (`S/hadoop/datatypes/ChromosomeRegion.java` lines 59 to 63).
- Conditions: with merge-bam a different sort (sequence, then position) and a single reduce task are used
  (`S/MapReduceRunner.java` lines 210 to 224); with align-only there are no reduce tasks (lines 220 to 221). Map output
  may be compressed with Snappy (`S/HalvadeResourceManager.java` lines 120 to 123).
- Cannot do: a reduce task that receives more than one region key handles them in one task; the reducer's cleanup
  calls this case "should not happen" and combines its outputs (AR1-18).
- Depends on: AR1-8.
- Place: `S/hadoop/partitioners/` (the three files above and `SimpleChrRegionComparator.java` lines 17 to 30);
  `S/hadoop/datatypes/ChromosomeRegion.java`, lines 29 to 96; `S/MapReduceRunner.java`, lines 206 to 231.

## AR1-10. The law of task size, in the code: the input is cut beforehand into compressed files of about 60 MB, each one map task (X-094 halvade)
- What it is: the account's C2 item 4 from the paper. A separate upload tool reads the paired input files, interleaves
  each pair, and writes compressed parts; a writer starts a new part when the compressed size passes the limit. One
  reader thread fills blocks of lines into a bounded queue; several writer threads each take blocks and write their own
  series of parts. A pair is never split across a block: when a block cannot take both reads of a pair, the block is
  closed, and a pair cut short by the end of a file is undone to the last checkpoint. In the main job the input format
  declares files not splittable, so each part is exactly one map task.
- Law: `private int bestFileSize = 60000000; // <64MB` (`U/HalvadeUploader.java` line 66); `if(tSize > maxFileSize) {
  writeData(...); part++; ...}` (`U/BaseInterleaveFiles.java` lines 80 to 90); `if(block.checkCapacity(LINES_PER_READ*2))
  { block.setCheckPoint(); ... if(!check) { block.revertToCheckPoint(); return -1; } }` (`U/input/PairedFastQReader.java`
  lines 39 to 59); `protected boolean isSplitable(JobContext context, Path file) { return false; }`
  (`S/hadoop/mapreduce/HalvadeTextInputFormat.java` lines 20 to 22). Downsampling to a maximum coverage: `maxNumLines =
  (4*refSize*maxCov)/(readSize*mthreads);` per writer thread (`U/HalvadeUploader.java` line 361), "by removing the last
  reads that are too much" (line 269).
- Sizes: 60,000,000 bytes per part by default, changeable with `-size` in MB (`U/HalvadeUploader.java` line 385;
  `D/preprocessing.rst` lines 4, 53); a block holds 50,000 lines, "~ only 3MB unzipped -> more accurate file sizes"
  (`U/input/ReadBlock.java` line 28); the queue holds 10 blocks per thread (`U/input/FileReaderFactory.java` lines 103,
  108); the reader polls the queue every 1,000 ms (line 62); read buffer 128 KB, write buffer 8 KB
  (`U/input/BaseFileReader.java` line 28; `U/BaseInterleaveFiles.java` line 31); default reference size 3,088,286,401
  and read size 151 for the coverage figure (`U/HalvadeUploader.java` lines 55 to 56); advised heap 16 GB (line 71);
  the documentation's example heap 32 GB (`D/preprocessing.rst` lines 11 to 15).
- Conditions: the size is checked after each block, so a part may exceed the limit by up to one block's compressed
  size. A part with nothing written is deleted (`U/BaseInterleaveFiles.java` lines 96 to 99). Aligned input files skip
  this step (`D/preprocessing.rst` line 6).
- Cannot do: the downsampling cuts the tail of each writer's share; it "Doesn't work with BAM inputs yet"
  (`U/HalvadeUploader.java` line 269).
- Depends on: none.
- Place: `U/HalvadeUploader.java`, lines 149 to 244 and 335 to 386; `U/BaseInterleaveFiles.java`, lines 30 to 115;
  `U/input/FileReaderFactory.java`, lines 57 to 136; `U/input/ReadBlock.java`, lines 27 to 95;
  `U/input/PairedFastQReader.java`, lines 37 to 60; `S/hadoop/mapreduce/HalvadeTextInputFormat.java`, lines 17 to 24.

## AR1-11. An unmodified external program is driven as a stream: the task writes into its input and a second thread turns its output into keyed records (X-094 halvade)
- What it is: each map task starts one aligner process (a singleton per task) at setup; every input line the map
  function receives is written to the process's standard input; a separate thread reads the process's standard output,
  parses each line into a record and writes it to the framework under its region keys (AR1-8). At cleanup the input is
  closed, the task waits for the process, then joins the reading thread. A small monitor thread keeps the process's
  state (1 running, 0 completed, -1 error). Writing to a process that is not running raises an error.
- Law: `instance = BWAMemInstance.getBWAInstance(context, binDir, task);` once per task (`S/hadoop/mapreduce/
  BWAMemMapper.java` line 46; singleton at `S/tools/BWAMemInstance.java` lines 99 to 106); `((BWAMemInstance)instance)
  .feedLine(value.toString());` (`BWAMemMapper.java` line 38); `if (proc.getState() != 1) { throw new
  IOException("Error when writing to process with current state " ...` (`S/tools/AlignerInstance.java` lines 99 to 102);
  close: `pbw.getSTDINWriter().close(); int error = pbw.waitForCompletion(); ... if(error != 0) throw new
  ProcessException("BWA mem", error); ssh.join();` (`BWAMemInstance.java` lines 85 to 95); the stream reader
  `while (mCurrentLine != null) { SAMRecord samrecord = parser.parseLine(...); ... advanceLine(); }` with "advance line
  even if bad line" (`S/utils/SAMStreamHandler.java` lines 90 to 99). The comment on starting the process: "needs to be
  streamed to output otherwise the process blocks ..." (`BWAMemInstance.java` lines 61 to 62).
- Sizes: the process gets the task's thread count through the environment (`CILK_NWORKERS`) and its arguments
  (`S/utils/ProcessBuilderWrapper.java` line 115).
- Conditions: the parser runs with lenient validation (`SAMStreamHandler.java` line 67). The two-pass RNA aligner does
  not stream: it writes the reads to local files and runs the aligner on them at cleanup (`S/tools/STARInstance.java`
  lines 72 to 87, 140 to 186); the older aligner writes intermediate files and starts its pairing step at close
  (`S/tools/BWAAlnInstance.java`, lines 90 to 210, scanned).
- Cannot do: an exception in the reading thread is logged and the thread ends (`SAMStreamHandler.java` lines 100 to
  102); in the lines read it does not fail the task by itself.
- Depends on: AR1-8, AR1-12.
- Place: `S/hadoop/mapreduce/HalvadeMapper.java`, lines 24 to 70; `S/hadoop/mapreduce/BWAMemMapper.java`, lines 33 to 51;
  `S/tools/BWAMemInstance.java`, lines 32 to 123; `S/tools/AlignerInstance.java`, lines 67 to 106;
  `S/utils/SAMStreamHandler.java`, lines 37 to 111; `S/utils/ProcessBuilderWrapper.java`, lines 29 to 179.

## AR1-12. A failed external program fails the task; the framework's retry runs it again, and the second attempt takes the lighter path (X-094 halvade)
- What it is: every external program is run and waited for; a non-zero exit code raises a `ProcessException`, which
  is a kind of `InterruptedException`. The reducer catches its own errors and rethrows them as `InterruptedException`
  with the stack trace, so the task attempt fails and the framework starts a new attempt. The reducer reads its attempt
  number from the attempt id: on the first attempt the faster preparation program (elPrep) is used if chosen; on any
  later attempt the slower one (Picard) is used, "for smaller peak memory".
- Law: `if(error != 0) throw new ProcessException(name, error);` (`S/tools/GATKTools.java` lines 478 to 479; the same in
  `S/tools/PreprocessingTools.java` lines 105 to 107, 148 to 150, 224 to 226, 253 to 255); `public class
  ProcessException extends InterruptedException` (`S/tools/ProcessException.java` line 26); `throw new
  InterruptedException(ex.getMessage() + "\n" + errors.toString());` (`S/hadoop/mapreduce/GATKReducer.java` lines 79 to
  84); `isFirstAttempt = taskId.endsWith("_0");` (line 90); `if(useElPrep && isFirstAttempt) elPrepPreprocess(...);
  else { if(!isFirstAttempt) Logger.DEBUG("attempt " + taskId + ", preprocessing with Picard for smaller peak memory");
  ... PicardPreprocess(...); }` (`S/hadoop/mapreduce/DnaGATKReducer.java` lines 41 to 52; the same in
  `RnaGATKReducer.java` lines 46 to 51).
- Sizes: the documentation sets the task timeout to 30 minutes, 1,800,000 ms, because "the execution time can vary to
  a certain degree" (`D/hadoop.rst` lines 136 to 143). elPrep's reduce container is 16 GB against 6 GB without it
  (AR1-2). The number of attempts is the framework's; the code sets none.
- Conditions: holds for the reduce side; the map side has no attempt-dependent branch in the members read. The
  documentation on finding an error: "It's highly likely that all reduce tasks give a similar result, so look at the
  stderr log of any reduce task", and run the failed command by hand from the log (`D/troubleshooting.rst` lines 7 to 8).
- Cannot do: a constant `RETRIES = 3` is declared and used nowhere in the system's sources (`S/utils/HalvadeFileUtils.java`
  line 41; searched across the 57 sources of the main system).
- Depends on: AR1-11, AR1-16.
- Place: `S/hadoop/mapreduce/GATKReducer.java`, lines 63 to 114; `S/hadoop/mapreduce/DnaGATKReducer.java`, lines 28 to
  81; `S/tools/GATKTools.java`, lines 467 to 483; `S/tools/ProcessException.java`, lines 26 to 55.

## AR1-13. Large shared inputs are fetched once per node under a file lock and checked by checksum before reuse (X-094 halvade)
- What it is: every task needs the reference files locally. Each node has a lock file in its scratch directory; a task
  takes the lock, copies a file from the shared file system only if it is not already present, and if present reads it
  whole through the checksumming reader: a checksum error deletes it and copies it again. Other tasks on the node wait
  for the lock, polling every second. The same is done for the index files of each aligner, the reference for the
  calling tools, the known-sites files and the gene file. Before the job, the driver checks that every required
  reference file exists on the shared file system and stops with the list of missing files.
- Law: `lock = f.tryLock(); int loop = 60; ... while(lock == null) { if (i % loop == 0) Logger.DEBUG("waiting for
  lock..."); Thread.sleep(1000); i++; lock = f.tryLock(); }` (`S/utils/HalvadeFileLock.java` lines 49 to 60);
  `lock.getLock(); if(!f.exists()) { fs.copyToLocalFile(...); } else { ... if(!checkCrc(lfs, to)) { f.delete(); ...
  fs.copyToLocalFile(fromPath, toPath); } }` (`S/utils/HalvadeFileUtils.java` lines 98 to 110); the check reads in
  blocks of 512 MB and treats a `ChecksumException` as "incorrect, needs to be redownloaded" (lines 68 to 90); the
  pre-run check `checkReferenceFilesAvailable` throws "missing files: ..." (lines 160 to 206).
- Sizes: poll 1,000 ms, a log line every 60 polls; read buffer `new byte[512*1024*1024]`; the comment "real check is
  52m 16s (chr1)" (line 88). The files per aligner: 6 for BWA, 7 for Bowtie2, 7 for Cushaw2, 3 for the calling tools,
  8 required and 2 optional for STAR (`S/utils/HalvadeFileConstants.java` lines 35 to 47).
- Conditions: when the reference is on a local or mounted file system no copy is made (`refIsLocal`,
  `HalvadeFileUtils.java` lines 276 to 279). The documentation: a job "terminated before it has finished" can leave the
  lock files in a state where the download does not happen correctly; the remedy is to delete the scratch folder or
  the lock files (`D/troubleshooting.rst` lines 10 to 13).
- Cannot do: the lock file is only marked for deletion at the process's exit (`lockfile.deleteOnExit()`,
  `HalvadeFileLock.java` line 64).
- Depends on: none.
- Place: `S/utils/HalvadeFileLock.java`, lines 21 to 78; `S/utils/HalvadeFileUtils.java`, lines 62 to 401.

## AR1-14. A large index is loaded once into a node's shared memory and used by every task on that node; the lock file records which index is loaded (X-094 halvade)
- What it is: for the RNA aligner, the first map task on a node loads the genome index into shared memory and writes
  into the lock file which pass's index it is (1 or 2). A later task reads the value: if it matches, the index is
  already there; if not, the other index is removed from shared memory first and the right one loaded. A map task
  that finds, at cleanup, that it is the last map task of the job (its task number equals the number of map tasks)
  unloads the index in pass 2. The cluster's physical memory check must be off, "due to the way Hadoop checks physical
  memory, which includes the shared memory".
- Law: `if(val == (runPass2 ? PASS2_LOCK_VAL : PASS1_LOCK_VAL)) ... else { ... loadSharedMemoryReference(starGen, true);
  // unload first ref first ... loadSharedMemoryReference(null, false); ... star_shmem_lock.forceWrite(bytes); }`
  (`S/hadoop/mapreduce/StarAlignPassXMapper.java` lines 79 to 101); `if(allTasksHaveStarted && runPass2) {
  star_shmem_lock.getLock(); ((STARInstance)instance).loadSharedMemoryReference(null, true); }` (lines 37 to 44); `return
  task == Integer.parseInt(conf.get("mapred.map.tasks"));` (`S/utils/HalvadeConf.java` line 324).
- Sizes: map container 6 GB with shared memory against 32 GB for a full private index (AR1-2); lock values 1 and 2.
- Conditions: needs `yarn.nodemanager.pmem-check-enabled` and `vmem-check-enabled` false (`D/hadoop.rst` lines 214 to
  225; the code checks the setting at `S/HalvadeResourceManager.java` line 63).
- Cannot do: the "last task" test compares this task's number with the total; it does not see whether other tasks on
  the node still run. The file-based bookkeeping of running and finished tasks is commented out and
  `addTaskRunning` returns true (`S/utils/HalvadeConf.java` lines 283 to 325).
- Depends on: AR1-13 (the lock), AR1-15.
- Place: `S/hadoop/mapreduce/StarAlignPassXMapper.java`, lines 25 to 109; `S/tools/STARInstance.java`, lines 242 to 254
  (by name); `D/hadoop.rst`, lines 214 to 226.

## AR1-15. A two-pass run with a single-reducer barrier between: the first pass's findings from all tasks are joined in one task and rebuild the shared input of the second pass (X-094 halvade)
- What it is: in pass 1 every map task aligns its part and emits the junctions it found plus the longest read length
  seen; one reduce task receives all of them, writes them to one file, rebuilds the genome index with them, and, on a
  cluster of more than one node, uploads the new index to the shared file system. Pass 2 is the normal align-and-call
  job using the new index. The pass-1 key has three kinds, told apart by a type field that also orders them: -2 the
  read length, -1 a junction line, 0 and up a count per region.
- Law: `pass1Job.setNumReduceTasks(1);` (`S/MapReduceRunner.java` line 160); the grouping compares the type only (`return sj2.getType()- sj1.getType();`, `S/hadoop/partitioners/GenomeSJGroupingComparator.java` line 38), so one reduce call takes all values of one type; the key's order `if(type == o.type) return
  secondary_key - o.secondary_key; else return type - o.type;` (`S/hadoop/datatypes/GenomeSJ.java` lines 81 to 86); the
  reducer `if(key.getType() == -1) { write each line } else if (key.getType() == -2) { overhang = key.getSecKey(); }
  else { count values }` (`S/hadoop/mapreduce/RebuildStarGenomeReducer.java` lines 61 to 83); rebuild and upload at
  cleanup (lines 85 to 131); `HalvadeConf.setReuploadStar(hConf, (!local && nodes > 1));` (`S/HalvadeOptions.java` line
  153). The read-length rule: `overhang = possibleOverhang; // overhang == max read length - 1;`
  (`S/tools/STARInstance.java` lines 80 to 84).
- Sizes: one reduce task; default overhang 100 (`RebuildStarGenomeReducer.java` line 53); the pass-1 reducer gets
  half a node's cores (AR1-2). The second pass's index location carries a time-stamped id (`S/HalvadeOptions.java`
  lines 196 to 200).
- Conditions: skipped if pass 1's output has `_SUCCESS` (AR1-1); not run for aligned input (`S/MapReduceRunner.java`
  lines 76 to 83).
- Cannot do: the counts per region key are collected and logged; their use is commented out (lines 89 to 92).
- Depends on: AR1-1, AR1-14.
- Place: `S/MapReduceRunner.java`, lines 110 to 168; `S/hadoop/mapreduce/RebuildStarGenomeReducer.java`, lines 45 to 165;
  `S/hadoop/datatypes/GenomeSJ.java`, lines 30 to 88.

## AR1-16. Inside a region's task the tools are told to work only on the intervals that hold data, computed while the records stream past (X-094 halvade)
- What it is: the reduce task walks its region's sorted records once through an iterator that also builds the list
  of covered intervals: a record that starts within 51 letters of the current interval's end extends it; otherwise the
  interval is closed and a new one begins. The interval list is written to a file and given to every later tool of the
  task as its interval argument (`-L`). With an exome filter file, the intervals are intersected with it; if nothing is
  left, the task produces no output. The known-sites file can likewise be cut to the intervals, widened by 301 letters.
  The tools of a region's task form a chain of files on local scratch; each step deletes its input after use unless
  the user keeps files, and the deleted bytes are counted.
- Law: `if(sam.getReferenceIndex() == currentChr && sam.getAlignmentStart() <= currentEnd + INTERVAL_OVERLAP){ extend }
  else { r.addRange(chrString, currentStart, currentEnd); start new }` (`S/utils/SAMRecordIterator.java` lines 77 to
  88); `"-L", region` in every tool call (`S/tools/GATKTools.java` lines 133, 166, 198, 257, 293, 320, 343, 403, 437);
  `if (region == null) { Logger.DEBUG("empty region file, no vcf results!!"); return null; }`
  (`S/hadoop/mapreduce/GATKReducer.java` lines 247 to 250); `if(region == null) return;`
  (`DnaGATKReducer.java` line 54).
- Sizes: `INTERVAL_OVERLAP = 51` (`SAMRecordIterator.java` line 29); `BED_OVERLAP = 301` (`S/tools/PreprocessingTools.java`
  line 81). The DNA chain: preparation, optional split step, optional local realignment, optional recalibration,
  calling (`DnaGATKReducer.java` lines 41 to 76). The heap of each tool's JVM is 80 % of the reduce container
  (`GATKTools.java` line 65; `PreprocessingTools.java` line 59).
- Conditions: the documentation calls the known-sites filtering one that "can improve performance in some cases but
  typically the overhead of converting is too big" (`D/options.rst` line 38).
- Cannot do: none stated.
- Depends on: AR1-9.
- Place: `S/utils/SAMRecordIterator.java`, lines 20 to 113; `S/utils/ChromosomeRange.java`, lines 29 to 118;
  `S/hadoop/mapreduce/GATKReducer.java`, lines 119 to 365; `S/hadoop/mapreduce/DnaGATKReducer.java`, lines 25 to 83.

## AR1-17. A check of the input's encoding, guessed per region from its first record, with a hard stop on an impossible value (X-094 halvade)
- What it is: unless the user forces the conversion, each region's task looks at its first record: if any quality
  value is above 60 the old encoding is assumed and every record of the region is shifted down by 31; a value that
  falls below zero after the shift raises an exception.
- Law: `if(max <= REASONABLE_SANGER_THRESHOLD) return QENCODING.SANGER; else return QENCODING.ILLUMINA;`
  (`S/tools/QualityEncoding.java` lines 32 to 38); `quals[i] -= fixQualityIlluminaToPhred; if ( quals[i] < 0 ) throw
  new QualityException(quals[i]);` (lines 45 to 47); the guess on the first record only
  (`S/utils/SAMRecordIterator.java` lines 52 to 54).
- Sizes: threshold 60; shift 31.
- Conditions: `--illumina` forces the conversion (`D/options.rst` line 41).
- Cannot do: the guess is made from one record per region. A `QualityException` raised by `next()` is logged and ends
  the iteration (`SAMRecordIterator.java` lines 89 to 92); one raised at the first record reaches the reducer's catch
  and fails the task (AR1-12).
- Depends on: AR1-16.
- Place: `S/tools/QualityEncoding.java`, lines 18 to 52; `S/utils/SAMRecordIterator.java`, lines 47 to 98.

## AR1-18. The join: each region uploads a result only if it holds something; one task merges them, keeping the best of duplicates at the same position (X-094 halvade)
- What it is: at the end of a reduce task its result file is uploaded to the output directory under the task attempt's
  name, only if it holds at least one record ("empty vcf file, not uploaded to vcf to avoid error when merging"). If a
  task produced more than one result file (more than one key reached it) they are combined locally first. A separate
  combine job with one reduce task reads all result files, keyed by sequence index and position; at one position it
  writes only the record with the highest quality score, unless the user asks for all.
- Law: `if(output != null && checkVcfIsNotEmpty(output)) { upload } else if (output !=null) { "empty vcf file, not
  uploaded ..." }` (`S/hadoop/mapreduce/HalvadeReducer.java` lines 87 to 99); `if(variantFiles.size() > 1) { // should
  not happen -> multiple keys per reducer ... runCombineVariants(...) }` (lines 74 to 83); the key `key.set((long)chromIdx
  << 32 | (long)(v.getStart() - 1))` (comment, `S/hadoop/mapreduce/VCFCombineMapper.java` line 33); `if(bestVar.get()
  .getPhredScaledQual() < tmpVar.get().getPhredScaledQual()) bestVar = tmpVar;` (`VCFCombineReducer.java` lines 63 to
  70); `combineJob.setNumReduceTasks(1);` (`S/MapReduceRunner.java` line 265). The output header is taken from the first
  result file found (`VCFCombineReducer.java` lines 84 to 100).
- Sizes: one combine task; the combine job's containers are 4 GB with 80 % heap (AR1-2).
- Conditions: `--report_all` keeps every record at a position (`D/options.rst` line 54). The combine can be run alone
  on an existing output (`--combine`, line 33).
- Cannot do: two different findings at the same position are reduced to one by score alone; the header comes from one
  file.
- Depends on: AR1-8 (duplication creates the duplicates this removes), AR1-9.
- Place: `S/hadoop/mapreduce/HalvadeReducer.java`, lines 69 to 126; `S/hadoop/mapreduce/VCFCombineMapper.java`, lines 29
  to 37; `S/hadoop/mapreduce/VCFCombineReducer.java`, lines 40 to 110; `S/MapReduceRunner.java`, lines 241 to 273.

## AR1-19. The law of instances against threads, at the tail: when fewer tasks remain than slots, the last tasks take more threads (X-094 halvade)
- What it is: the account's C2 item 5 gives the paper's law (many small instances before one multithreaded one). The
  code adds an option for the end of a phase: a task computes how many tasks remain after it (total map tasks minus its
  own number); if fewer remain than there are containers, it raises its threads to at least 6. In the reducer the same
  test sets the threads to 6.
- Law: `if(tasksLeft < containers ) threads = Math.max(6, threads);` (`S/tools/AlignerInstance.java` line 95);
  `tasksLeft = Integer.parseInt(context.getConfiguration().get("mapred.map.tasks")) - taskNr; if (redistribute &&
  tasksLeft < containers) { threads = 6; }` (`S/hadoop/mapreduce/GATKReducer.java` lines 109 to 113); `if(redistribute)
  { // assume this is after all other tasks and increase threads to 6! threads = 6; ...}` on a non-first attempt
  (`DnaGATKReducer.java` lines 45 to 50).
- Sizes: 6 threads. The documentation: "Only use when the cores per container is less than 4" (`D/options.rst` line 51).
- Conditions: off unless `--redistribute`; in the aligners it is applied by the older aligner, Bowtie2 and Cushaw2 at
  start (`BWAAlnInstance.java` lines 91 to 92 and the two others, by search), not by the default aligner in the lines
  read.
- Cannot do: the reducer's test uses the number of map tasks against its own reduce number, and the task's container
  size is not changed; the extra threads use cores the scheduler counts as given to other containers.
- Depends on: AR1-2.
- Place: `S/tools/AlignerInstance.java`, lines 94 to 96; `S/hadoop/mapreduce/GATKReducer.java`, lines 105 to 114;
  `S/hadoop/mapreduce/DnaGATKReducer.java`, lines 41 to 52.

## AR1-20. Counters of time, records and bytes per tool and per task, summed by the framework (X-094 halvade)
- What it is: each call of an external tool adds its wall time to a named counter; the map side counts input reads,
  records sent on, unaligned records and pairs on different sequences; the reduce side counts the records it
  prepared, the result files and the number of calling-tool runs; deleting a temporary file adds its size to a counter
  for its kind. The framework sums the counters over all tasks.
- Law: `context.getCounter(HalvadeCounters.TIME_GATK_RECAL).increment(estimatedTime);` and the like
  (`S/tools/GATKTools.java` lines 145 to 146 and the other tool calls); `if(f.exists()) context.getCounter(counter)
  .increment(f.length());` (`S/utils/HalvadeFileUtils.java` line 423).
- Sizes: 24 time counters, 2 input, 5 output, 5 file-size counters, 1 tool count and 1 heartbeat counter
  (`S/hadoop/mapreduce/HalvadeCounters.java` lines 23 to 69); the heartbeat thread around tool calls is commented out
  (`GATKTools.java` lines 471 to 477).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: AR1-11, AR1-16.
- Place: `S/hadoop/mapreduce/HalvadeCounters.java`, lines 23 to 69; the increments in the members of AR1-11 to AR1-16.

## AR1-21. The programs are shipped to every worker as one archive through the framework's cache; each tool's arguments can be extended by name (X-094 halvade)
- What it is: all external programs travel in one archive (`bin.tar.gz`) added to each job's cache; each task finds
  it by name and lists its contents to the log. The driver, when not told where the archive is, looks in its working
  directory for an archive that contains the calling tool's jar. The user may append arguments to any of 22 named
  tool calls; an unknown name stops the run.
- Law: `pass1Job.addCacheArchive(new URI(halvadeOpts.halvadeBinaries));` (`S/MapReduceRunner.java` lines 117, 192);
  `if(path.getName().startsWith("bin") && path.getName().endsWith(".tar.gz")) binDir = "./" + path.getName() + "/bin/";`
  (`S/hadoop/mapreduce/HalvadeMapper.java` lines 76 to 83); the search for the archive (`S/HalvadeOptions.java` lines
  698 to 729); `throw new ParseException("Program " + name + " not found, please use a valid name.");` (lines 945 to
  967).
- Sizes: 22 tool names (`S/HalvadeOptions.java` lines 926 to 935).
- Conditions: the calling tool's jar is licensed separately and must be added to the archive by the user
  (`D/introduction.rst` line 6; `D/run.rst` lines 4 to 12).
- Cannot do: none stated.
- Depends on: none.
- Place: `S/HalvadeOptions.java`, lines 698 to 729 and 926 to 967; `S/hadoop/mapreduce/HalvadeMapper.java`, lines 72 to
  86; `S/hadoop/mapreduce/HalvadeReducer.java`, lines 225 to 239.

## AR1-22. Records keyed by a sequence's index: a stated failure when two inputs number their sequences differently (X-094 halvade)
- What it is: the documentation's account of one failure: records are assigned to sequences by their index in the
  sequence dictionary; if an aligned input file lists the sequences in another order than the reference's dictionary,
  records are matched to the wrong sequences "between steps", and the duplicate-marking step runs so slowly on the
  resulting errors that it "seems stuck". The remedy given is to reorder the input's dictionary to the reference's.
- Law: "Halvade assigns the contig by index in the sequence dictionary when reading the bam files and this causes wrong
  matching between steps" (`D/troubleshooting.rst` line 18). In the code the map key holds the sequence index
  (`S/tools/AlignerInstance.java` line 130) and the reducer's header for aligned input is read from the first input file
  (`S/hadoop/mapreduce/HalvadeReducer.java` lines 151 to 152; `S/MapReduceRunner.java` lines 287 to 298).
- Sizes: none stated.
- Conditions: aligned input (`--bam`) whose dictionary order differs from the reference's.
- Cannot do: the code has no check of the two orders in the members read.
- Depends on: AR1-9.
- Place: `D/troubleshooting.rst`, lines 15 to 25.

---
## X-093 adam (bigdatagenomics/adam, master): read in part, stopped at the window line

Path prefixes: `G/` = `adam-master/adam-core/src/main/scala/org/bdgenomics/adam/`; `Doc/` = `adam-master/docs/`.
721 members (unzip -Z1). Read whole: `Doc/algorithms/reads.rst` (84), `bqsr.rst` (71), `dm.rst` (15), `ri.rst` (136),
`joins.rst` (30); `Doc/api/pipes.rst` (261), `Doc/api/joins.rst` (241); `Doc/benchmarks/algorithms.rst` (51),
`storage.rst` (68); `Doc/architecture/overview.rst` (60), `evidence.rst` (29); `G/ds/GenomeBins.scala` (75),
`G/util/ManualRegionPartitioner.scala` (35), `G/ds/InFormatter.scala` (72), `G/ds/OutFormatter.scala` (97),
`G/ds/ShuffleRegionJoin.scala` (lines 18 to 260 and 330 to 493 of 493). Read in part: `G/ds/GenomicDataset.scala` (3,939:
lines 80 to 130, 560 to 940, 1,018 to 1,108, 1,761 to 1,830, 2,905 to 3,090; the rest listed by its definitions only),
`G/ds/TreeRegionJoin.scala` (lines 18 to 140 of 268). Not read (the reader's window passed its line): `G/ds/ADAMContext.scala`
(4,579), `G/ds/read/MarkDuplicates.scala`, `RepairPartitions.scala`, `SingleReadBucket.scala`, the realignment and
recalibration members, `G/ds/GenomicPartitioners.scala`, `ReferencePartitioner.scala`, `G/util/ParallelFileMerger.scala`,
`FileMerger.scala`, `G/models/NonoverlappingRegions.scala`, the command-line members, `Doc/architecture/stackModel.rst`,
`schemas.rst`, `Doc/api/` other pages, `Doc/deploying/`. The account's C4 holds the report's and paper's account of the
same system; the entries below add what the code and documentation show.

## AR1-23. The pipe: one unmodified external program per partition, the partitions cut as equal stretches of the genome, records near a border sent to both sides and the outputs trimmed back to their own stretch (X-093 adam)
- What it is: to run an external program over aligned data, the genome is cut into bins of equal length, one bin per
  current partition; each record (its region widened by a flank) is keyed to every bin it touches and the data are
  repartitioned so that each partition holds one bin's records, sorted. On each non-empty partition a process is
  started; a separate thread writes the partition's records into its standard input through an input formatter (which
  adds the file header); the task reads the process's output lazily through an output formatter. Files named in the
  call are shipped to every worker and substituted into the command (`$0`, `$1`, `$root`). After the run, any output
  record that does not overlap its own partition's bin is dropped. The documentation: "we ensure that each subcommand
  runs over a contiguous section of the reference genome, and that data are sorted on this chunk. We provide control
  over the size of any flanking region" (`Doc/api/pipes.rst` lines 16 to 19).
- Law: `val bins = GenomeBins(totalLength / rdd.partitions.length, seqLengths)` (`G/ds/GenomicDataset.scala` line 808);
  `(bins.getStartBin(rr) to bins.getEndBin(rr)).map(b => (rr, b))` (line 820); `.repartitionAndSortWithinPartitions(
  ManualRegionPartitioner(bins.numBins))` (lines 830 to 831); `new Thread(ifr).start()` (line 876); the trim `val region =
  bins.invert(idx) ... iter.filter(x => { ... regions.exists(_.overlaps(region)) })` (lines 897 to 915). Bins:
  `parts = lengths.map(v => round(ceil(v.toDouble / binSize)).toInt)`; `get = contig2cumulParts(referenceName) + pos /
  binSize` (`G/ds/GenomeBins.scala` lines 34, 49 to 52).
- Sizes: the number of bins is the sum over sequences of ceil(length / bin size), so slightly above the partition count;
  flank size default 0 (line 790). The output formatter's timeout is optional, in seconds (lines 775 to 778).
- Conditions: unaligned data (no reference records) are piped partition by partition as they are, without the cut
  (lines 811, 833 to 835). The partitioner takes the destination from the key (`case (_, f2: Int) => f2`) and throws
  "Unable to partition key ... without destination assignment" otherwise (`G/util/ManualRegionPartitioner.scala` lines 26
  to 33). Cram is not piped "due to complexities around the reference-based compression" (`Doc/api/pipes.rst` line 75).
  The programs must be installed on every machine, on a shared file system, or run in a container (lines 150 to 161).
- Cannot do: the code's own notes: "TODO: support broadcasting files" (line 797) and "TODO: this should key with the
  reference region corresponding to a bin" (line 824). Bins are equal in length, not in data.
- Depends on: AR1-24 (the failure and timeout rule of the process).
- Place: `G/ds/GenomicDataset.scala`, lines 95 to 121 and 755 to 917; `G/ds/GenomeBins.scala`, lines 31 to 75;
  `G/ds/InFormatter.scala`, lines 22 to 71; `Doc/api/pipes.rst`, lines 1 to 161.

## AR1-24. A piped program that fails fails the task; one that runs too long is stopped and its partial output kept (X-093 adam)
- What it is: when the program's output is exhausted, the task waits for the process; a non-zero exit code raises an
  error that fails the task. With a timeout set, a partition whose run passes it is destroyed, a warning is logged, and
  the records already read are returned as the result.
- Law: `if (exitCode != 0) { throw new RuntimeException("Piped command %s exited with error code %d." ...` (`G/ds/
  OutFormatter.scala` lines 66 to 69); `if (hasTimedOut()) { warn("Piped command %s timed out after %d seconds." ...);
  process.destroy(); false }` (lines 47 to 51); documented as "If the partition times out, the partial results will be
  returned, and no exception will be logged" (`G/ds/GenomicDataset.scala` lines 775 to 778). As written, the wait after
  the output ends is `process.waitFor(timeLeft(timeout), ...)` with `timeLeft = (timeout * 1000L) - currTime`, the
  current clock time, not the time elapsed (`OutFormatter.scala` lines 41 to 44, 55 to 65); a process that does not exit
  in that wait is destroyed and counted as exit code 0 (line 63).
- Sizes: none stated.
- Conditions: the error stream of the process is passed to the task's own (`pb.redirectError(ProcessBuilder.Redirect.
  INHERIT)`, `GenomicDataset.scala` line 860).
- Cannot do: no retry is coded here; a failed task is retried by the engine.
- Depends on: AR1-23.
- Place: `G/ds/OutFormatter.scala`, lines 25 to 96.

## AR1-25. A sorted dataset carries the bounds of each partition, and the second dataset of a join is cut to those bounds, items on a border going to every partition they touch (X-093 adam)
- What it is: sorting by region can store, per partition, its first region and its furthest-reaching region (the
  maximum by sequence, end, start, so that one long item extends the bound). A second dataset is then co-partitioned to
  these bounds: each partition's span becomes an interval (the first partition of a sequence extended to its start, the
  last to its end; one partition alone on a sequence covers all of it; a partition spanning two sequences gives two
  intervals); each item, widened by the flank, is sent to every partition whose interval it overlaps. A sequence in the
  dictionary that no bound mentions is given to the last partition index seen before it. An even repartition of a sorted
  dataset numbers all items and sends item i to partition floor(i / average), never making more partitions than items.
- Law: `(iter ++ Iterator(firstRegion)).maxBy(f => (f._1.referenceName, f._1.end, f._1.start))` (`G/ds/GenomicDataset.scala`
  line 3059); `regionsWithIndices.dropWhile(!_._1.overlaps(paddedRegion)).takeWhile(_._1.overlaps(paddedRegion)).map(g =>
  ((f._1, g._2), f._2))` (lines 3027 to 3029); `assert(datasetToCoPartitionWith.isSorted, "Cannot copartition with an
  unsorted genomic dataset!")` (line 2924); even repartition `val average = count.toDouble / finalPartitionNumber ...
  ((f._2._1, (f._1 / average).toInt), f._2._2)` (lines 582 to 593); `def isSorted: Boolean = optPartitionMap.isDefined`
  (line 568). The note on when to use it: "best used under the condition that (repeatedly) repartitioning is more
  expensive than calculating the proper location of the records ... It will assign a record to multiple partitions if
  necessary" (lines 2910 to 2914).
- Sizes: none stated.
- Conditions: sorting refuses an item that maps to more than one place ("Cannot sort genomic dataset containing a
  multimapped element", lines 727 to 729); an unmapped item, or one whose sequence is not in the dictionary, throws under
  STRICT, is warned under LENIENT and dropped otherwise (lines 615 to 625, 668 to 684, 731 to 734).
- Cannot do: the partition map exists only after a sort that stores it; an unsorted dataset has none (line 568).
- Depends on: AR1-26.
- Place: `G/ds/GenomicDataset.scala`, lines 560 to 753 and 2,907 to 3,066.

## AR1-26. The shuffle region join: both sides sorted and co-partitioned, then a merge per partition with a sliding cache of the right side (X-093 adam)
- What it is: if neither side is sorted, the left is sorted with its partition bounds stored and the right is
  co-partitioned to it (AR1-25); if one side is sorted, the other is co-partitioned to it. The partitions of the two
  sides are zipped; per partition the left items are walked in order; right items are added to a cache while they start
  at or before the current left item or cover it; cache items wholly before the current left item are trimmed from the
  front; every cache item that overlaps the current left item is a hit. Outer joins keep a second cache of "victims":
  right items with no left partner, emitted at the end. The documentation calls the sort-and-balance step "a load
  balancing engine" that "improves performance by 10–100x" (`Doc/algorithms/reads.rst` lines 59 to 72) and says it is
  done "with a sampling method" and that the kept sort and bounds make later joins "much faster"
  (`Doc/algorithms/joins.rst` lines 13 to 25).
- Law: `case (false, false) => { val repartitionedRdd = sortLexicographically(storePartitionMap = true, partitions =
  partitions); (repartitionedRdd, genomicDataset.copartitionByReferenceRegion(repartitionedRdd, flankSize)) }`
  (`G/ds/GenomicDataset.scala` lines 1,769 to 1,778); `leftRdd.zipPartitions(rightRdd)(makeIterator)`
  (`G/ds/ShuffleRegionJoin.scala` line 61); advance `while (right.hasNext && (right.head._1.compareTo(until) <= 0 ||
  right.head._1.covers(until)))` (lines 352 to 357); prune `indexWhere(f => !(f._1.compareTo(to) < 0 &&
  !f._1.covers(to)))` (lines 374 to 385); hit `y._1.overlaps(currentLeftRegion)` (line 105).
- Sizes: the code's note on the in-place trimming: "we see roughly 25% improvement in runtime by doing things this way"
  (lines 364 to 367); the documented 10 to 100 times for load balancing.
- Conditions: "should be used if the right dataset is too large to send to all nodes and both datasets have high
  cardinality" (`Doc/api/joins.rst` lines 17 to 21). Join kinds only on this side: full outer, inner and group by left,
  left outer, right outer and group by left (lines 62 to 67).
- Cannot do: binning, the standard it replaces, "can never resolve extremely skewed data" (`Doc/algorithms/joins.rst`
  lines 7 to 9); this join groups only by the left side (`Doc/api/joins.rst` lines 186 to 189).
- Depends on: AR1-25.
- Place: `G/ds/ShuffleRegionJoin.scala`, lines 35 to 109 and 339 to 493; `G/ds/GenomicDataset.scala`, lines 1,761 to 1,781.

## AR1-27. The broadcast region join: the smaller side collected into one sorted array and sent to every worker, the other side left where it is (X-093 adam)
- What it is: the left side is collected into a sorted interval array ("It was going to be an ensemble of interval
  trees, but, that didn't work out"), broadcast, and each partition of the right side looks up its items' overlaps in a
  shallow copy of it; no shuffle. A broadcast can be built once and reused against many datasets. Left and full outer
  joins and grouping by the left side are not offered, because the left side is not partitioned and keeps no sort order.
- Law: `val broadcastTree = rightRdd.context.broadcast(tree)`; `val shallowCopyTree = broadcastTree.value.duplicate()
  ... shallowCopyTree.get(rr)` (`G/ds/TreeRegionJoin.scala` lines 40 to 64); `def broadcast() =
  GenomicBroadcast(..., rdd.context.broadcast(buildTree(flattenRddByRegions())))` (`G/ds/GenomicDataset.scala` lines
  1,087 to 1,091).
- Sizes: none stated in the code read. The benchmark page: the recalibration stage does not scale linearly because "the
  broadcast introduces a serial step that runs for several minutes, as the multiple gigabyte mask table is broadcast to
  all of the nodes" (`Doc/benchmarks/algorithms.rst` lines 16 to 21).
- Conditions: use when "the right side of your join is small enough to be collected and broadcast out, and the larger
  side of the join is unsorted and the data are too large to be worth shuffling, the data are sufficiently skewed that
  it is hard to load balance, or you can tolerate unsorted output" (`Doc/api/joins.rst` lines 23 to 29).
- Cannot do: left and full outer joins and group-by-left (lines 31 to 36, 191 to 196, 232 to 237).
- Depends on: none.
- Place: `G/ds/TreeRegionJoin.scala`, lines 26 to 131; `Doc/api/joins.rst`, lines 1 to 110 and 186 to 240.

## AR1-28. The documented forms of the three preparation stages and their measured scaling (X-093 adam)
- What it is: what the documentation states beyond the account's C4. Duplicate marking groups reads by name and read
  group into buckets, takes the 5' positions of the primary alignments, and keeps per group only the read or pair with
  the highest score; a variant that takes reads already grouped by fragment "eliminate[s] the first shuffle". Local
  realignment: targets are made by a map over all reads, sorted, and folded into maximal non-overlapping hulls by a
  merge of sorted sets; reads with no target go to a "null" target at random and are not realigned. Recalibration:
  the known-variant sites are broadcast; observations are emitted per base and aggregated into one table; the table is
  then applied in a second pass.
- Law: score "the sum of all quality scores in the read that are greater than 15" (`Doc/algorithms/dm.rst` lines 13 to
  15); hull merge: "if last(first) ∩ head(second) = ∅ return first + second else merge the two items and recurse"
  (`Doc/algorithms/ri.rst` lines 63 to 80); realign only if "the chosen consensus has a log-odds ratio (LOD) that is
  greater than 5.0", realigned reads' mapping quality "increased by 10" (lines 130 to 135); "E(P_err|cov) = (errors(cov)
  + 1) / (observations(cov) + 2)", a Beta(1, 1) prior (`Doc/algorithms/bqsr.rst` lines 58 to 66).
- Sizes: strong scaling on one 60-fold genome, one to four executors then doubling to 32, each executor 16
  hyperthreaded cores (32 threads) and 200 GB; "most of the algorithms in ADAM scale linearly" except recalibration
  (AR1-27); against the other toolkit's version 4, 1.4 times faster for recalibration and 1.1 times for duplicate
  marking (`Doc/benchmarks/algorithms.rst` lines 7 to 51). Storage: 20 % smaller than the compressed alignment format,
  the reference-compressed format 43 %; annotations 20 %; coverage 45 %; compressed variant text about 10 % smaller than
  the columnar store (`Doc/benchmarks/storage.rst` lines 27 to 68).
- Conditions: the duplicate-marking variant needs input in which "consecutive reads are from the same sequencing
  fragment" (`Doc/benchmarks/algorithms.rst` lines 45 to 51).
- Cannot do: the code of these three stages was not read in this account (see the list above).
- Depends on: AR1-27 (the broadcast in recalibration).
- Place: `Doc/algorithms/reads.rst`, `dm.rst`, `ri.rst`, `bqsr.rst` whole; `Doc/benchmarks/algorithms.rst`, `storage.rst`
  whole.
