# Account C37: the job-running software of laboratories, with scheduling (kit final design, step 2)

Reader C37. Finishes two packets left at the window line: X-261 (reader P38, `ACC-P38-labsched.md`, entries P38-45 to
P38-80) and X-257 (reader P37, `ACC-P37-labsched.md`, entries P37-16 to P37-20, with P37-21 to P37-34 owed). Field
account consulted first: `research-tree/build/units/kit-redo/FIELD-KIT-labsched.md` (head read; searched for WDL, A25,
A26, Spark, backpressure, push-based, stage-level: no entry for either text). Where an earlier reader of the same text
already wrote a mechanism, the entry here carries the same name and adds only what lies in the newly read lines. In the
field's own terms; nothing judged or carried over.

| id | key | text and plain copy | lines in plain copy | lines read here | entries |
|---|---|---|---|---|---|
| X-261 | A26 (configuration) | Apache Spark 4.3.0 configuration page; `research-runs/kit-redo-2026-12-07/kit/A-labsched/spark/configuration.txt` | 5866 | 3700-5866 (1-3699 read by P38) | 48 (C37-1 to C37-48) |
| X-257 | A25 (WDL spec) | WDL specification 1.3.0; `research-runs/kit-redo-2026-12-07/kit/A-labsched/wdl-spec/SPEC.master.md` | 14159 | 12400-14159 (1-12399 read by P37); for P37-21 to P37-34 the ranges named in P37's hand-back were re-read | 21 (C37-49 to C37-55; P37-21 to P37-34) |

Places are line ranges of the plain copy named for each text.

# X-261 (A26). Apache Spark configuration page, lines 3700 to 5866

Plain copy: `C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\kit\A-labsched\spark\configuration.txt`.
Lines 3700-5239 are the rest of "Runtime SQL Configuration" (one property per block: name, default, meaning, version
since); 5240-5399 "Static SQL Configuration"; 5401-5517 "Spark Streaming"; 5519-5564 SparkR; 5566-5576 GraphX;
5578-5587 cluster managers (names of pages only, no content); 5589-5631 environment variables; 5633-5665 logging;
5667-5720 configuration directory and Hadoop/Hive configuration; 5722-5731 custom resource scheduling; 5733-5738
stage-level scheduling; 5740-5866 push-based shuffle. A default is a configured value, not a measurement.

## C37-1. Shuffle file cleanup at the end of an SQL execution, and its cost in stage retries (X-261, A26)
- What it is: shuffle files written for one SQL execution can be deleted when the execution ends (classic, Spark
  Connect and Thrift server executions each have a switch). The cost: "this cleanup may cause stage retries and
  regenerate shuffle files if the same dataframe reference is executed again" (line 3711). A related switch marks the
  shuffle dependencies of a Spark Connect execution at its end so that "they will not be migrated during
  decommissions" (line 4840).
- Law: as quoted. Sizes: classic cleanup false (4.1.0); Connect cleanup = value of the deprecated
  `spark.sql.shuffleDependency.fileCleanup.enabled` (false); Thrift server cleanup false (4.2.0); skipMigration false.
- Conditions: the regeneration happens only "if the same dataframe reference is executed again".
- Cannot do: not stated. Depends on: P38-50 (decommission with block migration), P38-53 (external shuffle service).
- Place: lines 3709-3713, 3733-3737, 4832-4842, 5144-5148.

## C37-2. Batching of data passed between the JVM and Python workers (X-261, A26)
- What it is: rows sent to Python functions and back are grouped into batches whose size is capped by records and by
  bytes; batches can be compressed, prefetched and decompressed in the background, and handed over in columnar form.
- Law: "If both are set, each batch is created when any condition of both is met" (maxRecordsPerBatch and
  maxBytesPerBatch, line 3831); "If set to zero or negative there is no limit". Prefetch "Increases memory usage by up
  to one additional batch worth of Arrow vectors" (line 3795). Compression "may add CPU overhead but can provide
  substantial memory savings" (line 3801). "Regular string and binary types have a 2GiB limit for a column in a single
  record batch. Large variable types remove this limitation at the cost of higher memory usage per value" (line 3879).
  Lowering the Pandas UDF buffer "could make small Pandas UDF batch iterated and pipelined; however, it might degrade
  performance" (line 3909). Arrow optimisation of regular Python UDFs "can only be enabled when the given function
  takes at least one argument" (line 3987).
- Sizes: `arrow.maxRecordsPerBatch` 10000; `transformWithStateInPySpark.maxStateRecordsPerBatch` 10000; Python UDF
  `maxRecordsPerBatch` 100; zstd level 3 ("a good balance"); codec none by default; Pandas execution "requires more than
  4 bytes" of buffer; Arrow UDF concurrency level none ("can be useful if Python UDFs use I/O intensively", line 3981).
- Conditions: columnar input to Arrow UDFs bypasses "the ColumnarToRow and ArrowWriter conversion" when the upstream
  operator produces Arrow-backed batches (line 3861); schema validation of returned batches off by default (line 3855).
- Cannot do: SparkR Arrow transfer does not support "FloatType, BinaryType, ArrayType, StructType and MapType" (line
  3867); PySpark Arrow does not support "ArrayType of TimestampType" (line 3837).
- Depends on: P38-56 (Python worker reuse).
- Place: lines 3793-3881, 3907-3911, 3967-3989, 4003-4007.

## C37-3. Size thresholds that keep small data at the driver and send large data to the executors (X-261, A26)
- What it is: when Arrow batches become a DataFrame, "local collections are used in the driver side if the byte size of
  Arrow batches is smaller than this threshold. Otherwise, the Arrow batches are sent and deserialized to Spark internal
  rows in the executors" (line 3825). Local relations above a size are cached at the driver after serialisation and are
  split into chunks.
- Law: chunking: "A new chunk is created when either spark.sql.session.localRelationChunkSizeBytes or
  spark.sql.session.localRelationChunkSizeRows is reached ... a minimum of the two confs is used to determine the chunk
  size" (line 4792).
- Sizes: `arrow.localRelationThreshold` 48MB; `session.localRelationCacheThreshold` 1048576 bytes; chunk 16777216
  bytes; chunk 10000 rows.
- Conditions: none stated. Cannot do: not stated. Depends on: C37-2.
- Place: lines 3823-3827, 4784-4800.

## C37-4. File listing at the driver up to a number of paths, then by a distributed job (X-261, A26)
- What it is: during partition discovery the driver lists files itself; "If the number of detected paths exceeds this
  value during partition discovery, it tries to list the files with another Spark distributed job" (line 4876).
- Law: as quoted. Sizes: `sources.parallelPartitionDiscovery.threshold` 32 paths.
- Conditions: "effective only when using file-based sources such as Parquet, JSON and ORC".
- Cannot do: not stated. Depends on: none.
- Place: lines 4874-4878.

## C37-5. Top-K sort in memory below a limit, global sort with spill above it (X-261, A26)
- What it is: for "SELECT x FROM t ORDER BY y LIMIT m", "if m is under this threshold, do a top-K sort in memory,
  otherwise do a global sort which spills to disk if necessary" (line 4011).
- Law: as quoted. Sizes: `execution.topKSortFallbackThreshold` 2147483632.
- Conditions: SORT followed by LIMIT. Cannot do: not stated. Depends on: none.
- Place: lines 4009-4013.

## C37-6. An optimised path that falls back to the plain path on error (X-261, A26)
- What it is: several optimisations are tried and, if they fail, replaced by the unoptimised implementation instead of
  failing the query.
- Law: Arrow in PySpark: "will fallback automatically to non-optimized implementations if an error occurs" (line
  3843). Python transpilers: "Comma-separated list of Python transpilers to attempt, in order. The first transpiler that
  successfully produces a Catalyst expression is used" (line 4023); transpiling Python functions requires ANSI mode,
  "with ANSI off the transpiler falls back to interpreted Python and a warning is logged at UDF construction" (line
  4029). Metastore partition pruning: with the fallback on, on a MetaException Spark gets all partitions and prunes on
  the client; "Note that Spark query performance may degrade ... If this is disabled, Spark will fail the query
  instead" (line 4215); the fast fallback gets "the partition names first and then evaluating the filter expressions on
  the client side" (line 4221). Streaming: writes to listed sources "will fall back to the V1 Sinks" (line 5014).
- Sizes: Arrow fallback true; transpile off by default; metastore fallback false; fast fallback false.
- Conditions: transpiled functions "attempt to match the Python functionality but may not be 100% equivalent" (known
  differences: overflows, type coercion on comparison, implicit returns), and work only with non-Connect Spark (line
  4029). The fast fallback does not support predicates with TimeZoneAwareExpression (line 4221).
- Cannot do: as in Conditions. Depends on: none.
- Place: lines 3841-3845, 4021-4031, 4213-4223, 5012-5016.

## C37-7. Cancellation that interrupts running tasks, and a query timeout (X-261, A26)
- What it is: when a query is cancelled, its running tasks are interrupted, or (switch off) "all running tasks will
  remain until finished" (line 5128). The Thrift server can cancel a query automatically after a duration.
- Law: "If the timeout is set to a positive value, a running query will be cancelled automatically when the timeout is
  exceeded, otherwise the query continues to run till completion. If timeout values are set for each statement via
  java.sql.Statement.setQueryTimeout and they are smaller than this configuration value, they take precedence" (line
  5134); to cancel "right away without waiting task to finish", enable interruptOnCancel together.
- Sizes: `execution.interruptOnCancel` true; `thriftServer.queryTimeout` 0ms (off).
- Conditions: none beyond the above. Cannot do: not stated. Depends on: P38-75 (task reaper).
- Place: lines 3889-3893, 5126-5136.

## C37-8. Behaviour on corrupt or missing input and on existing output (X-261, A26)
- What it is (adds to P38-64, SQL file sources): with the switches on, "the Spark jobs will continue to run when
  encountering corrupted files [or missing files] and the contents that have been read will still be returned" (lines
  4053, 4065). Invalid partition paths can be skipped: "table with two partition directories 'table/invalid' and
  'table/col=1' will only load the latter directory" (line 4059). Unparsed JSON and CSV records go into a named column
  (line 3729). Names matching a pattern are skipped from listing, discovery and reads (line 4071).
- Law: hidden-file rule: default regex `^[._]`; "names starting with '_metadata' or 'common_metadata' are always
  listed, names ending in '.COPYING' are always skipped, and ''-prefixed names containing '=' (partition directories)
  are always kept"; an empty regex disables the filter, and "a hidden directory next to partition directories causes a
  conflicting directory structures error unless 'spark.sql.files.ignoreInvalidPartitionPaths' is enabled" (line 4071).
- Sizes: ignoreCorruptFiles false; ignoreMissingFiles false; ignoreInvalidPartitionPaths false; corrupt-record column
  `_corrupt_record`.
- Conditions: "effective only when using file-based sources such as Parquet, JSON and ORC".
- Cannot do: not stated. Depends on: none.
- Place: lines 3727-3731, 4051-4073.

## C37-9. Packing files into read partitions by an open cost (X-261, A26)
- What it is (adds to P38-63, the SQL settings): bytes per read partition are capped; a suggested maximum and minimum
  number of partitions rescale the split; a single partition too large makes the planner add a shuffle; output files
  can be capped in records.
- Law: maxPartitionNum: "Spark will rescale each partition to make the number of partitions is close to this value if
  the initial number of partitions exceeds this value" ("suggested (not guaranteed)", line 4083); minPartitionNum
  defaults to `spark.sql.leafNodeDefaultParallelism` (line 4095), which defaults to `SparkContext#defaultParallelism`
  (line 4305); maxSinglePartitionBytes: "Otherwise, The planner will introduce shuffle to improve parallelism" (line
  4347); maxRecordsPerFile "zero or negative, there is no limit" (line 4089).
- Sizes: `files.maxPartitionBytes` 128MB; maxPartitionNum none; minPartitionNum none; `maxSinglePartitionBytes` 128m;
  maxRecordsPerFile 0.
- Conditions: file-based sources only (Parquet, JSON, ORC). Cannot do: not stated.
- Depends on: P38-61 (default number of partitions).
- Place: lines 4075-4097, 4303-4307, 4345-4349.

## C37-10. Default number of partitions (X-261, A26)
- What it is (adds to P38-61): "The default number of partitions to use when shuffling data for joins or
  aggregations" (line 4822).
- Law: as quoted. Sizes: `spark.sql.shuffle.partitions` 200.
- Conditions: none stated. Cannot do: not stated. Depends on: P38-80 (adaptive execution re-cuts these at runtime).
- Place: lines 4820-4824.

## C37-11. Checks on values at write and at read: strict, lax or silent (X-261, A26)
- What it is: several switches decide whether a value that breaks a declared rule fails the query, is converted, or
  passes silently.
- Law: NOT NULL on file-source inserts: "When false (default), null values are silently accepted into NOT NULL
  columns" (line 4041). Store assignment: "ANSI ... disallows certain unreasonable type conversions such as converting
  string to int or double to boolean"; "legacy ... allows the type coercion as long as it is a valid Cast, which is
  very loose"; "strict ... doesn't allow any possible precision loss or data truncation" (line 4996). Duplicate map
  keys: "When EXCEPTION, the query fails ... When LAST_WIN, the map key that is inserted at last takes precedence" (line
  4317). Missing Parquet field IDs: "we will silently return nulls when this flag is enabled, or error otherwise" (line
  4593). CHAR/VARCHAR: with type info preserved "the length checks for CHAR/VARCHAR types is enforced" (line 4696);
  read-side padding "to better enforce CHAR type semantic in cases such as external tables" (line 4744). Generated
  columns: when allowed, "Missing nullable columns are filled with null. When false, all non-generated columns must be
  provided" (line 4119). Arrow returned batches validated against the expected schema only when switched on (line 3855).
- Sizes: enforceNotNull false; storeAssignmentPolicy ANSI; mapKeyDedupPolicy EXCEPTION; fieldId.read.ignoreMissing
  false; preserveCharVarcharTypeInfo false; readSideCharPadding true; allowNullableIngest true.
- Conditions: as stated per switch. Cannot do: not stated. Depends on: none.
- Place: lines 3853-3857, 4039-4043, 4117-4121, 4315-4319, 4591-4595, 4694-4698, 4742-4746, 4994-4998.

## C37-12. Failing fast at resolution time against failing later (X-261, A26)
- What it is: whether an error surfaces early (when metadata is resolved) or late (when the thing is used).
- Law: with format-class initialisation off, "a format class whose static initializer fails no longer fails fast at
  resolution time. It fails when the format is instantiated instead, which for a Hive serde scan is on the driver when
  the input splits are computed, and for a Hive serde write is on an executor ... Keep this true (the default) to
  preserve the fail-fast behavior" (line 4197). Aggregate pushdown to ORC or Parquet: "If statistics is missing from any
  ORC file footer, exception would be thrown" (lines 4497, 4551). Pivot without values: maximum distinct values
  "collected without error" (line 4683); transpose likewise (line 5188).
- Sizes: initializeMetastoreFormatClasses true; aggregatePushdown false (ORC and Parquet; MIN, MAX, COUNT); pivotMaxValues
  10000; transposeMaxValues 500.
- Conditions: "A table read through the built-in Parquet/ORC reader never instantiates the format, so there the
  initializer never runs" (line 4197). Cannot do: not stated. Depends on: none.
- Place: lines 4195-4199, 4495-4499, 4549-4553, 4681-4685, 5186-5190.

## C37-13. Bounded and truncated diagnostic output (X-261, A26)
- What it is: strings that describe plans, metadata, events and results are capped so that they do not exhaust
  memory; beyond the cap they are cut or replaced by a placeholder.
- Law: debug fields: "Any elements beyond the limit will be dropped and replaced by a "... N more fields" placeholder"
  (line 3759). Plan strings: "The default setting always generates a full plan. Set this to a lower value such as 8k if
  plan strings are taking up too much memory or are causing OutOfMemory errors in the driver or UI processes" (line
  4341). SQL text in events: "Defaults to no truncation. If set to 0, callsite will be logged instead" (line 5262).
  Eager evaluation: valid range 0 to Int.MaxValue - 1; out-of-range values "will be normalized" (line 4768). Plotting:
  "first 1000 data points" for top-n plots; "1000 data points will be randomly sampled" for sampled plots (line 4720).
- Sizes: maxToStringFields 25; maxMetadataStringLength 100 characters; maxPlanStringLength 2147483632; event truncate
  length 2147483647; eagerEval maxNumRows 20, truncate 20 characters per cell; plotting max_rows 1000;
  stackTracesInDataFrameContext 1.
- Conditions: none beyond the above. Cannot do: not stated. Depends on: none.
- Place: lines 3757-3761, 4333-4343, 4718-4722, 4760-4776, 4964-4968, 5260-5264.

## C37-14. Event log and bounded memory of the UI (X-261, A26)
- What it is (adds to P38-57, the SQL, Thrift and streaming histories): each user interface keeps only a bounded number
  of recent items; the rest is garbage-collected ("How many batches the Spark Streaming UI and status APIs remember
  before garbage collecting", line 5497).
- Law: as quoted. Sizes: Thrift UI retainedSessions 200, retainedStatements 200; streaming numRecentProgressUpdates 100;
  Structured Streaming UI retainedProgressUpdates 100, retainedQueries 100 (inactive); SQL ui.retainedExecutions 1000;
  Spark Streaming ui.retainedBatches 1000; SQL UI explain mode `formatted`.
- Conditions: none stated. Cannot do: not stated. Depends on: none.
- Place: lines 5054-5058, 5150-5160, 5210-5214, 5371-5393, 5494-5499.

## C37-15. Batch sizes set between per-batch overhead and running out of memory (X-261, A26)
- What it is: rows are read, written and cached in batches; larger batches cut overhead and improve compression but
  risk OOM. Column vectors reserve memory ahead of the next batch.
- Law: cache batches: "Larger batch sizes can improve memory utilization and compression, but risk OOMs when caching
  data" (line 4245). Reader and writer batches: "The number should be carefully chosen to minimize overhead and avoid
  OOMs" (lines 4503, 4509, 4563). Reservation: below the huge-vector threshold (or with it off) "spark reserves required
  memory * 2 memory; otherwise, spark reserves required memory * this ratio memory, and will release this column vector
  memory before reading the next batch rows" (line 4263).
- Sizes: inMemoryColumnarStorage.batchSize 10000 rows; ORC reader batch 4096 rows, writer batch 1024 rows; Parquet reader
  batch 4096 rows; hugeVectorReserveRatio 1.2; hugeVectorThreshold -1b (disabled); cache compression chosen per column
  "based on statistics of the data" (line 4251).
- Conditions: none beyond the above. Cannot do: not stated. Depends on: none.
- Place: lines 4243-4271, 4501-4511, 4561-4565.

## C37-16. Atomic replace on insert, and static against dynamic partition overwrite (X-261, A26)
- What it is: INSERT INTO ... REPLACE ON / REPLACE USING "atomically inserts new rows into a table after deleting all
  existing rows that match the new rows" by a condition or by key columns (lines 4275, 4281). INSERT OVERWRITE of a
  partitioned table: "In static mode, Spark deletes all the partitions that match the partition specification ... before
  overwriting. In dynamic mode, Spark doesn't delete partitions ahead, and only overwrite those partitions that have
  data written into it at runtime" (line 4888).
- Law: as quoted; the write option `partitionOverwriteMode` "takes precedence over this setting" (line 4888).
- Sizes: both REPLACE forms enabled (4.2.0); partitionOverwriteMode STATIC ("to keep the same behavior of Spark prior to
  2.3").
- Conditions: "this config doesn't affect Hive serde tables, as they are always overwritten with dynamic mode".
- Cannot do: not stated. Depends on: none.
- Place: lines 4273-4283, 4886-4890.

## C37-17. Pruning and pushdown, with the exact predicate re-checked after the scan (X-261, A26)
- What it is: filters are pushed into the data source (CSV, JSON, ORC, Parquet) and into the metastore so that
  "unmatching partitions can be eliminated earlier" (line 4209); a join key on a partition column generates a
  partition predicate (dynamic partition pruning, line 4377); a struct equality is decomposed into field equalities
  "pushed as additional hints for data skipping ... The original struct predicate is always retained as a post-scan
  filter for correctness" (line 4894).
- Law: as quoted. Parquet record-level filtering only "when 'spark.sql.parquet.filterPushdown' is enabled and the
  vectorized reader is not used" (line 4641).
- Sizes: CSV, JSON, ORC, Parquet filter pushdown true; metastorePartitionPruning true; dynamicPartitionPruning true;
  structPredicateDecompose true; recordLevelFilter false; manageFilesourcePartitions true.
- Conditions: metastore pruning requires metastore partition management (line 4203). Cannot do: not stated.
- Depends on: C37-6 (metastore pruning fallback).
- Place: lines 3745-3749, 4201-4211, 4285-4289, 4375-4391, 4531-4535, 4603-4607, 4639-4643, 4892-4896.

## C37-18. Runtime filters injected into the other side of a join, capped in number (X-261, A26)
- What it is: "if one side of a shuffle join has a selective predicate, or is a fully materialized, repeatable cache
  with evidence that pruning is beneficial, we attempt to insert a bloom filter in the other side to reduce shuffle
  data" (line 4443). For row-level operations, "Spark can execute a lightweight query at runtime to find what records
  match the condition ... allowing data sources to skip files that don't have to be processed" (line 4479).
- Law: inject only if the application side's aggregated scan size is over a threshold and the creation side's
  estimated size is under one, "unless the creation side is fully materialized and has accurate statistics" (lines 4431,
  4437); the materialised threshold "replaces the general creation-side threshold because scanning materialized output
  does not recompute its original plan" (line 4455). The count cap exists "to prevent driver OOMs with too many Bloom
  filters" (line 4485).
- Sizes: applicationSideScanSizeThreshold 10GB; creationSideThreshold 10MB; materializedCreationSideThreshold 100MB;
  expectedNumItems 1000000; maxNumItems 4000000; numBits 8388608; maxNumBits 67108864; runtimeFilter.number.threshold 10
  per query (non-DPP).
- Conditions: planning-time pushdown "is limited as not all expressions can be converted into data source filters and
  some expressions can only be evaluated by Spark (e.g. subqueries)" (line 4479). Cannot do: as in Conditions.
- Depends on: C37-17.
- Place: lines 4429-4487.

## C37-19. Merging subplans that differ only in their filters (X-261, A26)
- What it is: subquery plans differing only in filters are merged into one scan by propagating filters up to the
  enclosing aggregates (FILTER (WHERE ...) per aggregate).
- Law: "Merging two filtered scans broadens the combined filter to OR(f1, f2), which may reduce IO pruning (e.g.
  partition or file skipping) compared to the individual filters" (line 4413). Through joins, a filter attribute
  propagates "only ... when it originates from the non-nullable (preserved) side ... FullOuter joins are never
  eligible" (line 4419). For DataSource V2 scans with equal strict filters, "OR-widening cannot change the strict
  (enforced) row set", the enclosing Filter "re-checking exactness above the scan" (line 4401).
- Sizes: filterPropagation true; symmetric false ("enable once the behaviour has been validated in your workload");
  throughJoin false; dsv2 symmetric false.
- Conditions: as quoted. Cannot do: not stated. Depends on: C37-17.
- Place: lines 4399-4421.

## C37-20. Optimiser rules that can be excluded, except those needed for correctness; order of extensions (X-261, A26)
- What it is: a list of optimiser rules can be switched off; extensions add rules, strategies, parsers and functions.
- Law: "It is not guaranteed that all the rules in this configuration will eventually be excluded, as some rules are
  necessary for correctness. The optimizer will log the rules that have indeed been excluded" (line 4395). Extensions
  "are applied in the specified order ... For the case of parsers, the last parser is used and each parser can delegate
  to its predecessor. For the case of function name conflicts, the last registered function name is used" (line 5268).
  Projections that would duplicate expensive expressions are not collapsed (lines 4359, 4365, 4371).
- Sizes: excludedRules none; avoidCollapseUDFWithExpensiveExpr true; avoidDoubleFilterEval true;
  collapseProjectAlwaysInline false.
- Conditions: none beyond the above. Cannot do: as quoted. Depends on: none.
- Place: lines 4357-4373, 4393-4397, 5266-5274.

## C37-21. A small single-partition fragment run as one task, skipping the shuffle (X-261, A26)
- What it is: "eligible query fragments that read a small single-partition scan can run in a single task, skipping the
  shuffle that would otherwise be inserted before an operator such as a sort or aggregation. This avoids the scheduling
  overhead of an unnecessary shuffle for small, low-latency queries" (line 4491).
- Law: as quoted. Sizes: singleTaskExecution false (4.3.0).
- Conditions: "eligible" fragments only; the text does not list the eligibility rule. Cannot do: not stated.
- Depends on: none. Place: lines 4489-4493.

## C37-22. A checksum independent of row order compares task attempts; a mismatch re-runs the consumer stage (X-261, A26)
- What it is: each mapper computes a checksum "that is independent of the input row order" and returns it to the
  driver. Unlike the order-sensitive shuffle checksum used "to detect file corruption", "this checksum will be the same
  even if the shuffle row order changes and it is used to detect whether different task attempts of the same partition
  produce different output data or not (same set of keyValue pairs). In case the output data has changed across
  retries, Spark will need to retry all tasks of the consumer stages to avoid correctness issues" (line 4816).
- Law: as quoted; "retry all tasks of a consumer stage when we detect checksum mismatches with its producer stages"
  (line 4810).
- Sizes: orderIndependentChecksum.enabled true; enableFullRetryOnMismatch true (both 4.1.0).
- Conditions: none stated. Cannot do: not stated.
- Depends on: P38-54 (order-sensitive corruption detection), P38-73 and P38-74 (task and stage retries).
- Place: lines 4808-4818.

## C37-23. Spreading skewed keys across partitions (X-261, A26)
- What it is: rows with NULL equi-join keys in outer and anti joins may be spread across shuffle partitions "to reduce
  shuffle skew" (line 4828); in a storage-partitioned join "Spark will pick the side with less data size based on table
  statistics, group and replicate them to match the other side ... when certain partitions are assigned large amount of
  data" (line 4918).
- Law: cost of NULL spreading: "Null-aware join output partitioning does not satisfy a strict ClusteredDistribution, so
  downstream grouping, windowing, or equi-joins may require an extra shuffle. If one input is already hash partitioned,
  only the other input may be reshuffled into the null-aware layout, so the pre-shuffled input can keep its NULL skew"
  (line 4828).
- Sizes: spreadNullJoinKeys false (4.3.0); partiallyClusteredDistribution false.
- Conditions: partially clustered needs v2 bucketing and pushPartValues on (line 4918). Cannot do: as quoted.
- Depends on: P38-80 (skew join in adaptive execution), C37-24.
- Place: lines 4826-4830, 4916-4920.

## C37-24. Joins on data already partitioned by storage, avoiding the shuffle (X-261, A26)
- What it is: a source that reports its distribution lets Spark skip the shuffle for joins, aggregates, windows and
  sorts; bucketed scans are used only where an operator can use them.
- Law: automatic bucketed scan: "Do not use bucketed scan if 1. query does not have operators to utilize bucketing
  (e.g. join, group-by, etc), or 2. there's an exchange operator between these operators and table scan" (line 4852).
  Compatible partition values: "Spark will calculate a superset of partition values and pushdown that info to group
  partition nodes, which will use empty partitions for the missing partition values on either side" (line 4948). One
  side keyed: "spark will only shuffle the other side" (line 4954). Partition filter: "partitions without matches on the
  other side can be omitted for scanning, if allowed by the join type" (line 4924). Keys a subset of partition keys:
  "Spark will group the partitions by only those keys"; also gates grouping where keys collapsed "so that grouping them
  would produce a partition larger than any the source declared" (line 4906). Ordering on coalesce: sorted merge
  preserves full ordering but "uses more resources (priority queue, comparison overhead) than simple concatenation,
  especially when coalescing many partitions" (line 4942).
- Sizes: bucketing.enabled true; autoBucketedScan true; maxBuckets 100000; v2 bucketing true; pushPartValues true;
  shuffle (one side) false; partition.filter false; allowCompatibleTransforms false; allowKeysSubsetOfPartitionKeys
  false; partitionKeyOrdering false; preserveKeyOrderingOnCoalesce false; preserveOrderingOnCoalesce false; sorting
  false.
- Conditions: transforms such as `days(ts)` or `bucket(8, id)` are left out of derived orderings (lines 4930, 4936);
  dependencies among the switches as stated per key. Cannot do: not stated. Depends on: C37-23.
- Place: lines 4850-4866, 4898-4962.

## C37-25. Choice of join strategy by estimated size (X-261, A26)
- What it is: a broadcast join or a shuffled hash join is chosen by comparing sizes; when statistics are missing a
  fallback size is used.
- Law: "The shuffle hash join can be selected if the data size of small side multiplied by this factor is still
  smaller than the large side" (line 4846). Missing statistics: fall back to HDFS for non-partitioned Hive tables;
  "For non-partitioned data source tables, it will be automatically recalculated ... For partitioned data source and
  partitioned Hive tables, It is 'spark.sql.defaultSizeInBytes'" (line 4972). Join through union: pushed down "when
  every Union branch would broadcast the right side of the join ... avoiding materializing the entire Union result"
  (line 4425).
- Sizes: shuffledHashJoinFactor 3; maxBroadcastTableSize 8589934592b; statistics.fallBackToHdfs false;
  pushDownJoinThroughUnion false.
- Conditions: as quoted. Cannot do: not stated. Depends on: C37-26.
- Place: lines 4327-4331, 4423-4427, 4844-4848, 4970-4974.

## C37-26. The cost of keeping statistics accurate (X-261, A26)
- What it is: better estimates cost extra scans or slow down writes.
- Law: histograms "can provide better estimation accuracy ... collecting column statistics usually takes only one table
  scan, but generating equi-height histogram will cause an extra table scan" (line 4978); size auto-update: "if the
  total number of files of the table is very large, this can be expensive and slow down data change commands" (line
  4984); partition statistics in ANALYZE: "the command will also become more expensive" (line 4990).
- Sizes: histogram false; size.autoUpdate false; updatePartitionStatsInAnalyzeTable false.
- Conditions: as quoted. Cannot do: only equi-height histograms are supported (line 4978). Depends on: none.
- Place: lines 4976-4992.

## C37-27. Schema merged from all files or taken from one (X-261, A26)
- What it is: with merging off, "the schema is picked from a random data file" (ORC, line 4539) or "from the summary
  file or a random data file if no summary file is available" (Parquet, line 4629); with merging on, schemas of all
  files are collected and merged.
- Law: respecting summary files assumes "all part-files of Parquet are consistent with summary files ... This should be
  considered as expert-only option" (line 4647).
- Sizes: orc.mergeSchema false; parquet.mergeSchema false; respectSummaryFiles false; Hive Parquet mergeSchema false.
- Conditions: none beyond the above. Cannot do: not stated. Depends on: none.
- Place: lines 4177-4181, 4537-4541, 4627-4631, 4645-4649.

## C37-28. Configuration sources and their precedence (X-261, A26)
- What it is (adds to P38-45): static SQL configurations "are cross-session, immutable"; they are set by the config
  file, command-line options or the SparkConf creating the session, and users "can query ... but cannot set/unset them"
  (lines 5242-5244). Environment variables are read from `conf/spark-env.sh`, "a shell script" which "can give machine
  specific information such as hostnames" (lines 5591-5629). The configuration directory can be moved by
  `SPARK_CONF_DIR` (lines 5669-5671). Hadoop and Hive properties are passed as `spark.hadoop.*` and `spark.hive.*`
  (lines 5699-5703).
- Law: properties take precedence over the environment variables (`spark.pyspark.python` over `PYSPARK_PYTHON`, line
  5608; `spark.pyspark.driver.python`, line 5612; `spark.r.shell.command` over `SPARKR_DRIVER_R`, lines 5547, 5616).
  Codec precedence: "compression, orc.compress, spark.sql.orc.compression.codec" (line 4515) and "compression,
  parquet.compression, spark.sql.parquet.compression.codec" (line 4569). On YARN cluster mode, "Environment variables
  that are set in spark-env.sh will not be reflected in the YARN Application Master process" (line 5631); cluster-wide
  Hadoop/Hive files "cannot safely be changed by the application" (line 5697).
- Sizes: ORC codec zstd; Parquet codec snappy; `conf/spark-env.sh` "does not exist by default" (line 5596).
- Conditions: as quoted. Cannot do: not stated. Depends on: none.
- Place: lines 4513-4517, 4567-4571, 5240-5246, 5589-5631, 5667-5720.

## C37-29. Streaming checkpoints and how many batches stay recoverable (X-261, A26)
- What it is: streaming queries store checkpoint data at a location; a minimum number of recent batches is retained and
  recoverable, and older state, offset and commit log files may be cleaned up.
- Law: "The minimum number of batches that must be retained and made recoverable. This also controls the lifecycle of
  checkpoint files: state, offset and commit log files older than this many batches are eligible for cleanup. Must be
  positive" (line 5038).
- Sizes: checkpointLocation none; minBatchesToRetain 100; forceDeleteTempCheckpointLocation false; file-source cleaner
  threads 1.
- Conditions: none beyond the above. Cannot do: not stated. Depends on: none.
- Place: lines 5000-5004, 5018-5040.

## C37-30. A bounded queue for late epochs that stops the stream when full (X-261, A26)
- What it is: in continuous streaming, entries waiting for late epochs are queued; "If this parameter is exceeded by
  the size of the queue, stream will stop with an error" (line 5008).
- Law: as quoted. Sizes: epochBacklogQueueSize 10000 entries.
- Conditions: continuous mode. Cannot do: not stated. Depends on: none.
- Place: lines 5006-5010.

## C37-31. A global watermark from several operators (X-261, A26)
- What it is: with several watermark operators, the global watermark is "the minimum watermark reported across multiple
  operators" by default, or the maximum.
- Law: "This configuration cannot be changed between query restarts from the same checkpoint location" (line 5044); the
  event-time column of withWatermark is checked to be top-level (line 5116).
- Sizes: multipleWatermarkPolicy min; validateEventTimeWatermarkColumn true.
- Conditions: as quoted. Cannot do: as quoted. Depends on: C37-29.
- Place: lines 5042-5046, 5114-5118.

## C37-32. One active run per streaming query (X-261, A26)
- What it is: "Running multiple runs of the same streaming query concurrently is not supported. If we find a concurrent
  active run for a streaming query (in the same or different SparkSessions on the same cluster) and this flag is true,
  we will stop the old streaming query run to start the new one" (line 5098).
- Law: as quoted; stop waits for the execution thread for stopTimeout, "0 or negative values wait indefinitely" (line
  5104).
- Sizes: stopActiveRunOnRestart true; stopTimeout 0.
- Conditions: same cluster. Cannot do: concurrent runs of one query. Depends on: none.
- Place: lines 5096-5106.

## C37-33. Validation of state commits and of the state schema (X-261, A26)
- What it is: "Spark will validate that all StateStore instances have committed for stateful streaming queries using
  foreachBatch. This helps detect cases where user-defined functions in foreachBatch (e.g., show(), limit()) don't
  process all partitions, which can lead to incorrect results" (line 5080); the state schema is validated "against
  schema on existing state and fail query if it's incompatible" (line 5092).
- Law: as quoted. Sizes: commitValidation true; stateSchemaCheck true; state encoding `unsaferow`;
  transformWithState stateSchemaVersion 3.
- Conditions: commit validation "only applies to foreachBatch sinks without global aggregates or limits".
- Cannot do: as in Conditions. Depends on: C37-29.
- Place: lines 5078-5094, 5108-5112.

## C37-34. Micro-batch timing: batches without data, real-time mode, and the batch's own session (X-261, A26)
- What it is: the micro-batch engine may run "batches without data for eager state management for stateful streaming
  queries" (line 5050); real-time mode has a minimum long-running batch duration and checks operators and sinks against
  an allowlist (lines 5062-5068). A Python foreachBatch under Spark Connect runs bound to "a clone of the session that
  started the query ... This runs the batch under the configuration the streaming engine pins on the clone rather than
  the root session's" (line 3741). Session windows may merge sessions in the local partition before the shuffle, "to
  reduce the rows to shuffle, but only beneficial when there're lots of rows in a batch being assigned to same sessions"
  (line 5074).
- Law: as quoted. Sizes: noDataMicroBatches true; realTimeMode.minBatchDuration 5000ms; allowlistCheck true;
  useClonedSession true (4.3.0); local session merge false.
- Conditions: as quoted. Cannot do: with the cloned session the batch "no longer" combines with the root session (line
  3741, for the old behaviour). Depends on: none.
- Place: lines 3739-3743, 5048-5052, 5060-5076.

## C37-35. Backpressure: the receiving rate set from scheduling delay and processing time (X-261, A26)
- What it is: Spark Streaming can "control the receiving rate based on the current batch scheduling delays and
  processing times so that the system receives only as fast as the system can process. Internally, this dynamically
  sets the maximum receiving rate of receivers" (lines 5409-5412). Received data is chunked into blocks at an interval.
- Law: the dynamic rate "is upper bounded by the values spark.streaming.receiver.maxRate and
  spark.streaming.kafka.maxRatePerPartition if they are set" (lines 5412-5414); the first batch uses initialRate (line
  5421); a receiver maxRate of "0 or a negative number will put no limit on the rate" (line 5441); "each stream will
  consume at most this number of records per second" (line 5440).
- Sizes: backpressure.enabled false (1.5.0); initialRate not set; blockInterval 200ms, "Minimum recommended - 50 ms"
  (line 5430); receiver.maxRate not set; kafka.maxRatePerPartition not set; kafka.minRatePerPartition 1 record per
  second.
- Conditions: no formula of the rate controller is given here. Cannot do: not stated. Depends on: none.
- Place: lines 5405-5445, 5476-5492.

## C37-36. Write-ahead logs for received data and driver metadata (X-261, A26)
- What it is: "All the input data received through receivers will be saved to write-ahead logs that will allow it to
  be recovered after driver failures" (line 5451); the driver keeps a metadata WAL.
- Law: close the file after each record "when you want to use S3 (or any file system that does not support flushing)"
  (lines 5505, 5514).
- Sizes: receiver WAL false; closeFileAfterWrite false (driver and receiver).
- Conditions: as quoted. Cannot do: not stated. Depends on: C37-35 (receivers).
- Place: lines 5447-5455, 5501-5517.

## C37-37. Automatic unpersisting of streaming data, and graceful stop (X-261, A26)
- What it is: RDDs generated and persisted by Spark Streaming and the raw received data are cleared from memory
  automatically; turning this off keeps them accessible outside the application "at the cost of higher memory usage"
  (line 5464). On JVM shutdown the streaming context can be stopped "gracefully ... rather than immediately" (line 5472).
- Law: as quoted. Sizes: unpersist true; stopGracefullyOnShutdown false.
- Conditions: none stated. Cannot do: not stated. Depends on: none.
- Place: lines 5457-5474.

## C37-38. Checkpointing every so many iterations to cut a long lineage (X-261, A26)
- What it is: in Pregel, graph and messages are checkpointed at an interval "to avoid stackOverflowError due to long
  lineage chains after lots of iterations" (line 5573).
- Law: as quoted. Sizes: pregel.checkpointInterval -1 ("disabled by default").
- Conditions: none stated. Cannot do: not stated. Depends on: none.
- Place: lines 5570-5576.

## C37-39. Custom resources: requested, discovered by the executor, reported, assigned by address (X-261, A26)
- What it is: Spark "will use the configurations specified to first request containers with the corresponding
  resources from the cluster manager. Once it gets the container, Spark launches an Executor in that container which
  will discover what resources the container has and the addresses associated with each resource. The Executor will
  register with the Driver and report back the resources available to that Executor. The Spark scheduler can then
  schedule tasks to each Executor and assign specific resource addresses based on the resource requirements" (line
  5729). "It's then up to the user to use the assigned addresses".
- Law: requests at three levels: driver, executor, task amount (line 5727); discovery script required on YARN,
  Kubernetes and client-side Standalone driver; Kubernetes also needs a vendor (line 5727).
- Sizes: none stated here.
- Conditions: "requires that the resource have addresses that can be allocated by the scheduler" and a cluster manager
  "properly configured with the resources" (line 5725).
- Cannot do: "not available with local mode"; "local-cluster mode with multiple workers is not supported" (line 5731).
- Depends on: P38-72 (task slots).
- Place: lines 5722-5731.

## C37-40. Resource profiles meeting in one stage (X-261, A26)
- What it is (adds to P38-69, the overview): resource requirements can be set per stage, so "one ETL stage runs with
  executors with just CPUs, the next stage is an ML stage that needs GPUs ... rather then having to acquire executors
  with GPUs at the start of the application and them be idle while the ETL stage is being run" (line 5735).
- Law: with dynamic allocation off, "tasks with different task resource requirements will share executors with
  DEFAULT_RESOURCE_PROFILE"; with it on, "the current implementation acquires new executors for each ResourceProfile
  created and currently has to be an exact match. Spark does not try to fit tasks into an executor that require a
  different ResourceProfile than the executor was created with. Executors that are not in use will idle timeout"; more
  than one profile on an RDD throws an exception by default; with merging on, "a simple max of each resource within
  the conflicting ResourceProfiles" (line 5738).
- Sizes: one ResourceProfile per stage by default.
- Conditions: "only available for the RDD API in Scala, Java, and Python"; YARN, Kubernetes and Standalone (line 5736).
- Cannot do: fitting tasks into executors of another profile (line 5738). Depends on: P38-77 (dynamic allocation).
- Place: lines 5733-5738.

## C37-41. Push-based shuffle: map output pushed to remote services and merged per partition (X-261, A26)
- What it is: "a best-effort approach to push the shuffle blocks generated by the map tasks to remote external shuffle
  services to be merged per shuffle partition. Reduce tasks fetch a combination of merged shuffle partitions and
  original shuffle blocks as their input data, resulting in converting small random disk reads by external shuffle
  services into large sequential reads" (line 5742); better locality for reducers "helps minimize network IO".
- Law: enabled for a stage only with at least max(mergersMinStaticThreshold, mergersMinThresholdRatio x reducer
  partitions) merger locations ("a reduce stage which has 100 partitions ... requires at least 5", line 5808; "with 1000
  partitions ... at least 50 mergers", line 5815). Blocks above maxBlockSizeToPush "are not pushed ... fetched in the
  original manner" (line 5830). The driver waits finalize.timeout after all mappers finish before finalising, "Setting
  this too long could potentially lead to performance regression" (line 5794); it waits for finalisation "only if total
  shuffle data size is more than this threshold" (line 5856); merge finalisation starts after a fraction of map
  partitions completed their push (line 5863). The merged file is served "in MB-sized chunks"; chunk too high raises
  memory on both sides, too low raises the number of RPC requests (lines 5764-5769). Batch size "slightly higher than
  spark.storage.memoryMapThreshold default which is 2m as it is very likely that each batch of block gets memory mapped
  which incurs higher overhead" (line 5841).
- Sizes: server manager NoOp (disabled); minChunkSizeInMergedShuffleFile 2m; mergedIndexCacheSize 100m; push.enabled
  false; finalize.timeout 10s; maxRetainedMergerLocations 500; mergersMinThresholdRatio 0.05; mergersMinStaticThreshold
  5; numPushThreads = executor cores; maxBlockSizeToPush 1m; maxBlockBatchSize 3m; merge.finalizeThreads 8 ("it could
  potentially take seconds for a large shuffle to finalize", line 5848); minShuffleSizeToWait 500m;
  minCompletedPushRatio 1.0.
- Conditions: "improves performance for long running jobs/queries which involves large disk I/O during shuffle.
  Currently it is not well suited for jobs/queries which runs quickly dealing with lesser amount of shuffle data" (line
  5744); "only supported for Spark on YARN with external shuffle service" (line 5746).
- Cannot do: as in Conditions. Depends on: P38-53 (external shuffle service).
- Place: lines 5740-5866.

## C37-42. Limits on what data and queries may load or reveal (X-261, A26)
- What it is: a schema string read from a file can name a class that Spark loads: "Because the class name is taken
  from the data being read, a crafted file can make Spark load an arbitrary class from the classpath" (line 5200); it
  can be blocked with an allow list of classes. The reflect functions can be limited to methods matching an allow
  list; option values and string parts matching a regex are redacted in explain output; tracebacks with locals print
  "every local variable in the call stack, including sensitive data like passwords or API keys" (line 3963).
- Law: "A method is allowed when its class.method name fully matches at least one of the patterns. When the list is
  empty (the default), all such invocations are allowed" (line 5355).
- Sizes: allowCreatingUDTFromString true (4.1.3); allowedDynamicUDTClasses empty; reflect.allowList empty;
  redaction.options.regex `(?i)url`; tracebackWithLocals false.
- Conditions: as quoted. Cannot do: not stated. Depends on: none.
- Place: lines 3961-3965, 4748-4758, 5198-5208, 5353-5357.

## C37-43. Two-phase aggregation and its bypass (X-261, A26)
- What it is: aggregation normally runs as "a two-phase Partial+Final aggregation across a shuffle"; the bypass "skips
  the pre-shuffle partial aggregation and runs a single Complete-mode aggregation after the shuffle", which "can improve
  performance when group cardinality is high and the pre-shuffle reduction ratio is low" (line 3885).
- Law: "no effect on queries containing DISTINCT aggregate functions, where the partial aggregation phases are required
  for correctness and are always applied" (line 3885).
- Sizes: bypassPartialAggregation false (4.3.0).
- Conditions: as quoted. Cannot do: as quoted. Depends on: none.
- Place: lines 3883-3887.

## C37-44. Bounded retries of pipeline flows (X-261, A26)
- What it is: "Maximum number of times a flow can be retried" (line 4677).
- Law: as quoted. Sizes: pipelines.maxFlowRetryAttempts 2 (4.1.0).
- Conditions: none stated. Cannot do: not stated. Depends on: none.
- Place: lines 4675-4679.

## C37-45. Memory caps for Python code at the driver (X-261, A26)
- What it is: "When set, it caps the memory for Python execution to the specified amount. If not set, Spark will not
  limit Python's memory usage and it is up to the application to avoid exceeding the overhead memory space shared with
  other non-JVM processes" (line 4689).
- Law: as quoted. Sizes: planner.pythonExecution.memory none (MiB).
- Conditions: "Windows does not support resource limiting and actual resource is not limited on MacOS" (line 4690).
- Cannot do: as in Conditions. Depends on: P38-47 (memory overhead).
- Place: lines 4687-4692.

## C37-46. Logs, tracebacks and profilers for diagnosis (X-261, A26)
- What it is: plain-text logs by default; from 4.0.0 structured JSON logs that "include all MDC information" and can be
  queried with Spark SQL by a fixed schema (lines 5645-5663); the task name can be added to plain logs with
  `%X{task_name}`, and custom data via local properties (line 5641). Python tracebacks are simplified to hide the worker
  and (de)serialisation frames; the JVM stack trace is hidden from PySpark errors unless switched on; error messages
  have formats PRETTY, DEBUG, MINIMAL, STANDARD ("Stack traces are only shown for internal errors (SQLSTATE XX***)",
  line 3789). Python workers can log and be profiled ("perf" or "memory").
- Law: as quoted.
- Sizes: structuredLogging.enabled false; error.messageFormat PRETTY; simplifiedTraceback true ("works only with
  CPython 3.7+", line 3951); hideTraceback false; jvmStacktrace false; worker logging false; profilers none.
- Conditions: none beyond the above. Cannot do: not stated. Depends on: none.
- Place: lines 3787-3791, 3919-3965, 4700-4716, 4730-4740, 5633-5665.

## C37-47. Metadata caches with a size and a lifetime (X-261, A26)
- What it is: partition file metadata is cached in memory, shared by all tables up to a byte size (line 4191); the
  metadata caches (partition file and session catalog) can be given a time to live (line 5343). The default storage
  level of cached datasets is memory and disk (line 3765).
- Law: TTL "only has an effect when this value having a positive value (> 0)" and requires the Hive catalogue, a
  positive cache size and partition management (line 5343).
- Sizes: filesourcePartitionFileCacheSize 262144000 bytes; metadataCacheTTLSeconds -1000ms (off);
  defaultCacheStorageLevel MEMORY_AND_DISK; cache serializer default (Arrow serializer available, "zero-copy columnar
  reads", line 5250).
- Conditions: as quoted. Cannot do: not stated. Depends on: none.
- Place: lines 3763-3767, 4189-4193, 5248-5252, 5341-5345.

## C37-48. Smaller items of the read lines (X-261, A26)
- Isolation of client libraries per Hive version: shared prefixes are loaded by a classloader shared between Spark SQL
  and a Hive version (JDBC drivers); barrier prefixes "should explicitly be reloaded for each version of Hive"; the
  metastore client jars are builtin (Hive 2.3.10), maven, path or a classpath, which "should be the same version as
  spark.sql.hive.metastore.version" (lines 5276-5325, 5335-5337).
- Order between JDBC sessions: a Fair Scheduler pool can be set per JDBC client session (lines 5138-5142); in
  single-session mode "All the JDBC/ODBC connections share the temporary views, function registries, SQL configuration
  and the current database" (line 5331). Adds to P38-67.
- Moving-window aggregation by a block-chunked segment tree: "Smaller values reduce per-partition memory and speed up
  tree build for small partitions, but make the tree deeper and increase query cost for wide frames. Larger values
  amortize build cost and shrink the tree but increase the per-block prefix/suffix scan cost within a block"; block
  65536 rows, "tuned for partitions on the order of tens of thousands to millions of rows"; off by default (lines
  5222-5232).
- Reading a stored version of a table: 'name@v123' reads version 123, a timestamp suffix reads as of that time "to
  millisecond precision" (lines 5162-5178).
- SparkR backend liveness: heartbeats every 100 s "to prevent connection timeout"; connection timeout 6000 s; 2 backend
  threads (lines 5523-5564).
- Cluster managers: the page only names the YARN, Kubernetes and Standalone pages (lines 5578-5587).
- Text with no mechanism of how work is organised: the remaining properties of lines 3700-5239 (types, formats, parser
  syntax, time zones, compatibility flags) were read and hold none.
- Place: as given per item.


# X-257 (A25). WDL specification 1.3.0, lines 12400 to 14159, and the entries P37 owed

Plain copy: `C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\kit\A-labsched\wdl-spec\SPEC.master.md`.
Lines 12400-12465 end the standard library (`length`); 12466-12930 "Input and Output Formats"; 12931-13648 "Appendix A:
WDL Value Serialization and Deserialization"; 13650-14001 "Appendix B: WDL Namespaces and Scopes" (including
"Evaluation Order"); 14003-14159 "Appendix C: Example Data" (data files used by the conformance tests; no mechanism).
Most of the volume is example workflows with their example inputs and outputs. The entries C37-49 to C37-55 hold the
newly read lines; after them come P37-21 to P37-34 under the numbers the hand-back of P37 reserved, written from the
line ranges it named (re-read here).

## C37-49. Inputs and outputs in one standard JSON form, addressed by fully qualified name (X-257, A25)
- What it is: "WDL uses JSON as its native serialization format for task and workflow inputs and outputs" (line
  12468). Workflow inputs are "a single JSON object that contains one member for each top-level workflow input", named
  by the input's fully qualified name (12476); outputs likewise, "one member for each top-level workflow output;
  subworkflow and task outputs are not provided" (12569). Nested call inputs may be given in the JSON when the engine
  supports `allow_nested_inputs`, "provided the call does not already specify a value for the input"; "When a `call`
  appears within a `scatter`, setting the value of an input applies to every instance of the call" (12478). An optional
  input may be omitted or set to JSON `null`, which overrides a default (12505-12547).
- Law: "All WDL implementations are required to support the standard JSON input and output formats. WDL compliance
  testing is performed using test cases whose inputs and expected outputs are given in these formats" (12472); other
  mechanisms are allowed "so long as they are documented, and/or tools are provided to interconvert" (12472). Numbers
  "follow the JSON number grammar ... must also be within the range of the WDL type" (12470). Engines "are only required
  to support workflow execution, and not necessarily task execution, so a JSON input format for tasks is not specified"
  (12497). Input files: the engine resolves and stages them; at minimum "POSIX absolute file paths"; relative paths are
  suggested to resolve against the input JSON's directory or the launch directory (12501-12503). Output files must
  "persist following a successful execution of the workflow"; relative output paths against the output JSON's
  directory or "a single common directory containing all the workflow outputs" (12608-12610).
- Sizes: none stated.
- Conditions: pretty printing "recommended (but not required)" (12604).
- Cannot do: task-level input JSON not specified (12497).
- Depends on: P37-16 (conformance tests), P37-31 (fully qualified names), P37-32 (allow_nested_inputs).
- Place: Input and Output Formats; lines 12466-12547, 12567-12610.

## C37-50. Requirements and hints overridden from the input at run time (X-257, A25)
- What it is: "Requirement and hint attributes can be specified (or overridden) for any task in the JSON input file. To
  differentiate requirements and hints from task inputs, the `requirements` or `hints` namespace is added after the task
  name" (12551), e.g. `"wf.task1.requirements.memory": "16 GB"`, `"wf.subwf.task3.requirements.container":
  "mycontainer:latest"` (12555-12559).
- Law: "Overriding an attribute for a task nested within a `scatter` applies to all invocations of that task" (12563).
  "a WDL implementation must support overriding requirements and hints regardless of whether it supports the
  `allow_nested_inputs` workflow hint. Requirements and hints specified in the input JSON always supersede values
  supplied directly in the WDL. Any hints that are not supported by the execution engine are ignored" (12565).
- Sizes: the example values only (16 GB memory, 2 cpu, disks "100").
- Conditions: as quoted. Cannot do: not stated.
- Depends on: P37-27 (requirements), P37-33 (hints), C37-49.
- Place: Specifying / Overriding Requirements and Hints; lines 12549-12565.

## C37-51. An explicit listing of file and directory inputs, for reproducibility and job-output reuse (X-257, A25)
- What it is: "There is no guarantee that executing a workflow multiple times with the same input file or directory URIs
  will result in the same outputs. For example the contents of a file may change between one execution and the next, or
  a file may be added to or removed from a directory" (12614). "To help ensure the reproducibility of workflow
  executions, and to support job output reuse features of the runtime engine (sometimes called "call caching"), it is
  strongly recommended that runtime engines support the more explicit extended format" (12616). A file or directory is
  then an object with `type`, `location`, `basename` and, for a directory, a `listing` "nested to any degree"
  (12620-12631).
- Law: "If the basename differs from the actual file name at the given location, the file must be localized with the
  given basename" (12624, 12631). With a listing: "If a file were added to the source directory between one execution
  and the next, the new file would be ignored since it doesn't appear in the listing. If a file were removed from the
  source directory between one execution and the next, the workflow execution would fail because the input directory
  would not match the expected structure" (12635). Without `location`, "`basename` and `listing` are both required, and
  all files/directories in the listing must have a location that is an absolute path or URI" (12623); a listing can
  assemble one input directory "from files that originate from disparate locations" (12672). "It is recommended that
  the runtime engine support additional attributes to promote reproducibility, such as a file checksum" (12633).
- Sizes: none stated.
- Conditions: the extended format is strongly recommended, not required (12616).
- Cannot do: the simple form gives no guarantee of the same outputs (12614).
- Depends on: P37-24 (localisation), P37-22 (File as snapshot).
- Place: Extended File/Directory Input/Output Format; lines 12612-12697.

## C37-52. Typed passage of values between the engine and the command, with errors where the form is ambiguous (X-257, A25)
- What it is: when a command is instantiated the engine "must evaluate all expression placeholders (`~{...}` and
  `${...}`) in the command and coerce their values to strings" (12933). Compound values reach the command as JSON
  (`write_json`) or by delimitation: one argument joined by a separator (`sep`), each value prefixed with an option
  (`prefix`), one value per line in a file (`write_lines`), or tab-separated lines (`write_tsv`, `write_map`,
  `write_object`, `write_objects`) (13007-13014). Results come back from stdout, stderr or files through `read_json`,
  `read_lines`, `read_tsv`, `read_map`, `read_object(s)` (13016-13020).
- Law: a `read_*` of a primitive: "The file must contain a single value of the expected type, with optional whitespace.
  The value is read as a string and then converted to the appropriate type, or raises an error if the value cannot be
  converted" (12949). "A JSON `number` is always deserialized to a WDL `Float`, which may then be coerced to an `Int`"
  (12715); "When a JSON `array` is deserialized to WDL, each element of the array must be coercible to a common type"
  (12723); a JSON object becomes an `Object`, "each member value is deserialized to its most likely WDL type" (12729).
  "There is no natural or unambiguous serialization of a `Pair` to JSON. Attempting to serialize a `Pair` results in an
  error" (12733); a `Map` with non-`String` keys likewise (12830); the suggested conversions are to a two-element array,
  a struct, or a struct of key and value arrays ("This is the suggested approach", 12834); a Map to an array of pairs "is
  less desirable as it requires the use of a `scatter`" (12891). A Pair "cannot be directly serialized to a `String`, nor
  can it be deserialized from a string or a file" (13236). Object member values from TSV "are always of type `String`
  whereas struct member types must be coercible from `String`" (13648).
- Sizes: none stated.
- Conditions: "the best method will vary by command" (12933).
- Cannot do: as quoted for Pair and non-String Map keys.
- Depends on: P37-25 (file functions), P37-17 (command template).
- Place: JSON Serialization of WDL Types; Appendix A; lines 12699-12930, 12931-13648.

## C37-53. What a nested scope exports, and names reserved in every enclosing scope (X-257, A25)
- What it is: namespaces are the document, the task (inputs, outputs, private declarations, a `requirements`
  namespace), the workflow (inputs, outputs, private declarations, calls, nested bodies) and struct instances
  (13656-13671). "All members of a namespace must be unique within that namespace", but two imported sub-namespaces may
  hold the same name because their fully qualified names differ (`foo.baz` and `bar.baz`) (13673-13679). In a task the
  output section is a nested scope: "Expressions in the output scope may reference declarations in the task scope, but
  the reverse is not true. This is because declarations in the task scope are evaluated when a task is invoked ...
  while declarations in the output scope are only evaluated after execution of the command is completed" (13698); the
  workflow's output section likewise "has access to - but cannot be accessed from - the workflow scope" (13744).
- Law: "Every nested scope implicitly "exports" all of its declarations and call outputs": a scatter exports them as
  `Array[X]` and "does not export its scatter variable"; a conditional exports them as `X?` (13774-13778). "When the
  user makes a declaration within a nested scope, they are essentially reserving that name in all of the higher-level
  scopes so that it cannot be reused" (13807; the invalid example 13811-13831). Structs and `requirements` sections "are
  namespaces, but they lack scope because their members cannot reference each other" (13957).
- Sizes: none stated.
- Conditions: as quoted. Cannot do: not stated.
- Depends on: P37-19 (scatter), P37-20 (conditional), P37-31 (namespaces).
- Place: Appendix B, Namespaces, Scopes; lines 13650-13832, 13955-13957.

## C37-54. All references acyclic; a cycle would deadlock (X-257, A25)
- What it is: "if each declarations in a scope were placed as a node in a graph with directed edges to all of the
  declarations referenced in its initializer expression, then the WDL would only be valid if there were no cycles in
  that graph" (13836). In the example `i -> j -> mytask -> i`, "trying to execute this workflow would result in a
  deadlock" (13872).
- Law: as quoted. "Cycles can be tricky to detect, for example when they occur between declarations in different scopes
  within a workflow" (13874); a declaration in one scatter may use a value exported from another scatter (13897-13898),
  but references both ways between two scatter bodies form a cycle; "One way to avoid such cyclic dependencies would be
  to create two separate `scatter`s over the same input array" (13926).
- Sizes: none stated.
- Conditions: as quoted. Cannot do: not stated.
- Depends on: P37-18, C37-53.
- Place: Cyclic References; lines 13834-13953.

## C37-55. A workflow is a DAG of calls; the engine orders them by data dependency; "after" adds an order with no data (X-257, A25)
- What it is (adds to P37-18, the appendix's statement): "the order in which statements are evaluated depends on the
  availability of their dependencies, not on the linear orderering of the statements in the document" (13961).
- Law: "All values in tasks and workflows *can* be evaluated as soon as - but not before - their expression inputs are
  available; beyond this, it is up to the execution engine to determine when to evaluate each value" (13963). "the
  `command` section cannot be instantiated until all input and private declarations are evaluated, and the `output`
  section cannot be evaluated until the command successfully completes execution. This is true even for private
  declarations that follow the `command` positionally in the file" (13965). Forward references "are allowed, so long as
  all declarations can ultimately be processed as an acyclic graph" (13967; example and its dependency list
  13969-14001).
- Sizes: none stated.
- Conditions: as quoted. Cannot do: not stated.
- Depends on: C37-54.
- Place: Evaluation Order; lines 13959-14001.


## P37-21. Static analysis and dynamic evaluation: errors as early as possible (X-257, A25)
- What it is: "WDL is processed in two distinct phases by the implementation: static analysis and dynamic evaluation"
  (3953). Static analysis parses the document and infers types, checking "compatibility between the expected and actual
  types of all declarations, expressions, and calls"; dynamic evaluation evaluates expressions and calls "at runtime,
  when all of the user-specified inputs are available" (3955-3956). "An implementation should raise an error as early as
  possible when processing a WDL document": `sub(i, "2", "4")` with an `Int` must fail in static analysis "rather than
  waiting until runtime"; a `File f = "hello.txt"` whose file is missing fails when the value is created (3958-3977). An
  enum restricts a value "such that the execution engine can validate the input prior to executing the workflow";
  with a `String` "the error will not be caught until runtime, perhaps after the workflow has already run for several
  hours" (1904); an invalid enum choice name "must raise an error during input validation" (4238).
- Law: coercions: "Whether a coercion is valid is determined from the source and target types during static analysis
  ... Any other coercion is invalid, and an implementation must raise an error for it. The error must be raised during
  static analysis, unless the source type is known only during dynamic evaluation, such as the type of a `Union` value.
  In that case, the error is raised when the coercion is attempted"; "Some valid coercions may still fail during dynamic
  evaluation because the source value cannot be represented by the target type" (2196-2198). Non-empty arrays:
  "Attempting to assign an empty array literal to a non-empty `Array` declaration results in an error. Otherwise, the
  non-empty assertion is only checked at runtime" (1431). A "simple" expression (literals, operations on literals,
  function calls with literal arguments excluding file functions) "can be evaluated unambiguously without any knowledge
  of the runtime context ... An execution engine may choose to replace a simple expression with its literal value during
  static analysis" (2723). Command placeholders "must contain expressions that are valid when analyzed statically";
  a placeholder in a commented-out Bash line still fails static analysis ("The fact that the placeholder occurs in a
  commented line of the Bash script doesn't matter"), test config `"fail": true` (5264-5305).
- Sizes: none stated.
- Conditions: as quoted. Cannot do: the engine does not interpret the command as Bash (5266).
- Depends on: P37-22 (validation at value creation).
- Place: Static Analysis and Dynamic Evaluation; Type Coercion; Expressions; Enum; Command Section; lines 1428-1434,
  1900-1907, 2192-2200, 2719-2726, 3951-3977, 4235-4240, 5264-5305.

## P37-22. Immutable values; a File is a snapshot, canonicalised and validated when it is created (X-257, A25)
- What it is: "In WDL *all* types represent immutable values. For example, a `File` represents a logical "snapshot" of
  the file at the time when the value was created. It is impossible for a task to change an upstream value that has
  been provided as an input - even if it modifies its local copy, the original value is unaffected" (570). Type
  conversion "is non-destructive - the converted value can be considered to be a new value" (2053). When a File or
  Directory value is created (a declaration is evaluated, or a String is coerced), the path is canonicalised (`.` and
  `..` resolved, symbolic links resolved to their targets, relative made absolute, trailing separators removed) and
  validated: "The path must exist at value creation time. If the path does not exist, an error occurs immediately",
  must be readable, and a File cannot be a directory nor a Directory a file (1120-1125).
- Law: "After canonicalization, two `File` or `Directory` values that refer to the same underlying resource are
  considered equal for all comparison operations, even if they were initialized from different string representations"
  (1131); "Equality relationships between `File` and `Directory` values are preserved throughout workflow execution,
  including before and after task input localization" (2887); a String compared with a File is first coerced and
  canonicalised (2889). An optional `File?` whose path does not exist "is set to `None`" (1178). Relative paths: outside
  the output section, relative to the WDL document's parent directory; inside it, relative to the task's execution
  directory (1174-1176). "Remote files must be treated as read-only. For remote files, localization occurs as part of
  value creation" (1168). Example: `data/hello.txt` and `data/../data/hello.txt` compare equal and are localised once
  (2983).
- Sizes: none stated.
- Conditions: during task execution, writing a file needs a writable parent directory; writing a directory needs it to
  exist and be writable (1164-1166). Within a WDL file only local literal paths must be supported (1162).
- Cannot do: not stated.
- Depends on: P37-24 (localisation).
- Place: Types; Files and Directories; Path Canonicalization and Validation; Relative and Absolute Paths; Equality;
  lines 564-571, 1116-1236, 2050-2055, 2885-2983.

## P37-23. Outputs must exist; de-localisation keeps names and same-parent groups and resolves links (X-257, A25)
- What it is: output declarations are evaluated "only after the task's command completes successfully, enabling any
  files generated by the command to be used to determine its value" (5378). "All `File` and `Directory` outputs are
  required to exist when the output section is evaluated ..., otherwise the task will fail. However, an output may be
  declared as optional ..., in which case the value will be undefined if the file does not exist" (5592). "The execution
  engine may need to "de-localize" `File` and `Directory` outputs. For example, if the WDL is executed on a cloud
  instance, then the outputs must be copied to cloud storage after execution completes successfully" (5658).
- Law: "When an execution engine stores `File` outputs outside the task's execution directory, it must preserve their
  same-parent relationship: output files that had the same parent directory must be placed in the same storage
  directory" (5380). "When a `File` or `Directory` is de-localized, its name and contents (including subdirectories) are
  preserved, but not necessarily its local path. Any hard- or soft-links shall be resolved into regular
  files/directories" (5660): a 10 MB file `a` and a soft link `b -> a` become two files of 10 MB each, which a next task
  receives as "two independent files ... with identical contents" (5664-5678). Relative output paths are relative to the
  execution directory; absolute ones "in a container-dependent way" and may not be supported by all engines (5546).
  `glob` collects zero, one or many files (5492).
- Sizes: the example file of 10 MB (5666, 5674-5675).
- Conditions: a subset of a directory is output by building a directory of soft links, since WDL "does not have any
  built-in way to specify that an output `Directory` should only contain a subset of files" (5680-5698).
- Cannot do: as in Conditions.
- Depends on: P37-17 (order of task steps), P37-25 (glob).
- Place: Task Outputs; File, Directory, and Optional Outputs; lines 5376-5700.

## P37-24. Input localisation: before any expression, once per equal resource, names and parents kept (X-257, A25)
- What it is: "`File` and `Directory` inputs may require localization to the execution environment", e.g. an
  `https://` URL "must first be downloaded to the machine where the task is being executed" (4593). Files and
  directories "are localized into the execution environment prior to evaluating any expressions", so references in
  input declarations, private declarations and the command "are always replaced with the local paths" (4595).
- Law: equal resources: "the execution engine should localize the resource once, and all references to those
  declarations should resolve to the same localized path" (4596). Placement rules: the basename "must be preserved";
  "Two distinct input files with the same basename must be located separately, to avoid name collision"; "Two input
  files that originate from the same "parent" must be localized into the same directory" (parent = parent directory for
  local paths; for a URI "the entire URI up to the last '/' of the path"; otherwise engine-defined) (4597-4604). "The
  above rules do *not* guarantee that two files will be localized to the same directory *unless* they originate from
  the same parent location"; a tool that needs co-location should co-locate by soft links in the command (4607-4651).
  Versioning file systems: the first version is placed by the rules; "Subsequent files that would otherwise overwrite
  this file are instead placed in a subdirectory named for the version" (`/execution_dir/path/to/1.1/A.txt`)
  (4655-4659). Read-only: engines "should" treat inputs as read-only; "starting in WDL 2.0 engines **must**" (4631-4633).
  `localization_optional` (hint, default `false`): `true` "indicates that the contents of the `File` inputs may be
  streamed on demand", e.g. "using a `fifo`" for a file processed "once in linear fashion" (6438-6446).
- Sizes: example versions 1.0 and 1.1 (4659).
- Conditions: as quoted. Cannot do: co-location of files from different parents is not guaranteed (4607).
- Depends on: P37-22 (canonical equality).
- Place: Task Input Localization; Special Case: Versioning Filesystem; localization_optional; lines 4591-4660,
  6438-6446.

## P37-25. File functions: read only where the file exists, write under random temporary names, all or fail (X-257, A25)
- What it is: rules for functions that take or make `File` or `Directory` values.
- Law: "if the entire contents of the [file] cannot be read/written for any reason, the calling task or workflow fails
  with an error. Examples of failure include ... not having appropriate permissions, resource limitations (e.g., memory)
  when reading the file, and implementation-imposed file size limits" (8871; again 9726, and for writes "insufficient
  disk space", 9901). Writes: "the implementation should generate a random file name in a temporary directory so as not
  to conflict with any other task output files" (8873, 9899). Restrictions (8877-8879): (1) a path-only function "may be
  called anywhere, whether or not the file exists"; (2) a function that reads "may only be called in a context where the
  input file exists ... if the file is written during the execution of the `command`, then it may only be read in the
  task's `output` section", including `stdout` and `stderr`; (3) a writing function may be called anywhere, but "writing
  a file in a workflow is discouraged since it may have the side-effect of creating a permanent output file that is not
  named in the output section", which "may require the engine to persist that file to cloud storage". `glob` returns
  files (not directories) "in the same order as would be matched by running `echo <glob>` in Bash from the task's
  execution directory"; symlinks to files are included, to directories excluded, broken symlinks included; "not
  evaluated recursively" in standard Bash (9023-9029). `join_paths`: only the first path may be absolute, "If any
  subsequent paths are absolute, it is an error" (8953). `read_tsv` of an empty file returns an empty array (9724).
- Sizes: none stated.
- Conditions: glob results "depend on coordination with the Bash implementation provided in that container"; for
  portability a container image should be given (9105).
- Cannot do: as in Conditions.
- Depends on: P37-23, P37-26.
- Place: File Functions; basename; join_paths; glob; read_tsv; write functions; lines 8867-9105, 9722-9728, 9898-9903.

## P37-26. One file-system context per workflow invocation; moving an evaluation must not change what a path denotes (X-257, A25)
- What it is: "Every top-level workflow invocation has a single logical file system context, which is established by
  the execution engine when the workflow begins and remains fixed for the duration of the invocation. Subworkflows
  inherit the context of their parent workflow" (6988). Relative paths in workflow expressions resolve against the
  parent directory of the WDL document holding the expression; absolute ones from the root of the context (6988).
- Law: "All `File` values created by workflow expressions refer to resources in the workflow's file system context ...
  This applies to expressions in all workflow scopes, including `scatter` and conditional bodies" (6990). "An execution
  engine may evaluate workflow expressions on different physical machines, but moving an evaluation must not change the
  resource denoted by a `File` value or path. The engine must provide the evaluating machine with access to the resource
  in the workflow's file system context, or fail the workflow if it cannot; it must not reinterpret the path against the
  machine's local file system. Task input localization may change the path used inside a task, but it does not change
  the underlying resource represented by the `File`" (6992). Example: the same string coerced to File at top level and
  in three scatter iterations gives equal Files (6994-7036).
- Sizes: none stated. Conditions: as quoted. Cannot do: not stated.
- Depends on: P37-22, P37-24.
- Place: Workflow File System Context; lines 6986-7036.

## P37-27. Requirements: minimums enforced, immediate failure if not provisionable, defaults fixed by the specification (X-257, A25)
- What it is: the `requirements` section holds "the minimum requirements needed to run a task and the conditions under
  which a task should be interpreted as a failure or success"; only attributes defined by the specification are
  allowed, others go to `hints` (5713). Values may be expressions over input and private declarations (5719), e.g.
  `container: "ubuntu:~{ubuntu_version}"` (5742).
- Law: "all resource requirements within the `requirements` section must be enforced by the engine. If the engine is not
  able to provision the requested resources, then the task immediately fails" (5715). "Default values for the optional
  attributes are directly defined by the WDL specification to encourage portability ...; execution engines should not
  provide additional mechanisms to set default values" (5717); "if it is not specified by the user, then it must be set
  to the specified default value" (5780). `cpu` and `memory` are minimums, "must be available prior to instantiating the
  command"; the engine "may provision more" (request 0.5 CPU may get 1.0; 1 GB may get 4 GB in blocks of 4 GB)
  (5873, 5930). `gpu`/`fpga`: the engine "must guarantee that at least one of each of the request types of accelerators
  is available or immediately fail the task prior to instantiating the command" (5986). `disks`: persistent volumes of a
  minimum size, read-write; without a mount point mounted at the execution root; a mount point must be absolute and not
  exist or be empty with enough space, and "should be assumed to be ephemeral"; in an array "only one of them is allowed
  to omit the mount point" (6051-6107). `container`: a URI `protocol://location`, `docker` protocol at minimum, unknown
  protocols ignored (5795); an array lists containers that "must resolve to containers that are equivalent ... the task
  should produce the same outputs regardless of which of the containers is used", the engine choosing the "best" one
  (5799); "The execution engine must cause the task to fail immediately if it is not able to resolve at least one of the
  URIs to a runnable container" (5862); "it is recommended to use the most specific possible URI ... the digest or a
  specific version tag rather than `latest`" (5797).
- Sizes: defaults: container `"*"` (any POSIX environment, container or host, 5785-5788); cpu 1; memory 2 GiB; gpu false;
  fpga false; disks 1 GiB (Int and bare sizes in GiB). Units at minimum B, KB, MB, GB, TB, KiB, MiB, GiB, TiB,
  case-insensitive, trailing "B" optional (5768-5776). Test examples: cpu 2, memory 2 GiB, disks "/mnt/outputs 10 GiB",
  ["2", "/mnt/outputs 4 GiB", "/mnt/tmp 1 GiB"].
- Conditions: with `"*"` or no container "the execution behavior is determined by the execution engine"; such a task
  "should be careful to only use built-in Bash operations and tools specified as mandatory by the POSIX standard"
  (5793). Example tests needing hardware carry capabilities in their test config (e.g. 5913-5919).
- Cannot do: arbitrary keys (5713).
- Depends on: C37-50 (run-time override), P37-33 (hints).
- Place: Requirements Section; Units of Storage; container, cpu, memory, gpu and fpga, disks; lines 5709-6155.

## P37-28. Retries and success codes: max_retries and return_codes (X-257, A25)
- What it is: `max_retries` "specifies the maximum number of times a task should be retried in the event of failure";
  `return_codes` "specifies the return code, or set of return codes, that indicates a successful execution of a task"
  (6163, 6187).
- Law: "The execution engine must retry the task at least once and up to (but not exceeding) the specified number of
  attempts" (6163); "The execution engine may choose to define an upper bound (>= 1) on the number of retry attempts that
  it permits" (6165); "A value of `0` means that the task as not retryable, and therefore any failure in the task should
  never result in a retry by the execution engine, and the final status of the task should remain the same" (6167). A
  task exiting with a listed code "must be considered successful if possible (i.e., assuming all output expressions are
  evaluated successfully)" (6187). `"*"`: all codes are success; `Int`: only that code; `Array[Int]`: any listed code
  (6181-6183).
- Sizes: max_retries default 0 (example 4, line 6173); return_codes default 0. Tests: `exit 1` with return_codes 1
  succeeds; `exit 42` with [1, 2, 5, 10] fails (test config `"fail": true, "return_code": 42`); `exit 42` with "*"
  succeeds (6191-6311).
- Conditions: as quoted. Cannot do: not stated.
- Depends on: P37-29 (attempt counter), P37-23 (outputs must evaluate).
- Place: max_retries; return_codes; lines 6157-6311.

## P37-29. The task variable: attempt number, previous attempt's allocations, actual allocations, end time (X-257, A25)
- What it is: since requirements and hints "can be specified or overridden at runtime, and the execution engine has some
  latitude in whether and how it fulfills them", the engine defines an implicit `task` variable telling the task its
  actual allocations and metadata (6707-6713).
- Law: members (6715-6732): `name`; `id` (suggested to include task name, alias, and "The index of the task instance,
  if it is within a scatter statement"); `container` (or `None` on the host); `cpu` (> 0); `memory` in bytes (> 0); `gpu`
  and `fpga` (empty arrays when none); `disks` (mount point to initial bytes; may grow, e.g. autoscaling volumes);
  `max_retries`; `attempt` ("must be `0` the first time the task is executed, and incremented by `1` each time the task
  is retried"); `previous` (requirements computed for the previous attempt: memory, cpu, container, gpu, fpga, disks,
  max_retries; "All fields are `None` on the first try", 2033-2045); `end_time` ("A value of `0` means that the execution
  engine does not impose a time limit. A value of `None` means that the execution engine cannot determine whether the
  runtime of the task is limited. A positive value is a guarantee that the task will be preempted at the specified time,
  but is *not* a guarantee that the task won't be preempted earlier"); `meta`, `parameter_meta`, `ext`. "If the runtime
  engine is not able to provide the actual value of a requirement, then it must provide the requested value instead, or
  the default value" (6734). `return_code` only in the output section (6738-6740). In `requirements` and `hints` only
  `name`, `id`, `attempt`, `previous`, `meta`, `parameter_meta`, `ext` are available; all members in `command` and
  `output` (6802).
- Sizes: the example grows requirements by attempt: `cpu: task.attempt + 1`, `memory: "~{256 * (2 ** task.attempt)}
  MB"`, `max_retries: 1`, failing on attempt 0 (6812-6830).
- Conditions: as quoted. Cannot do: not stated.
- Depends on: P37-27, P37-28, C37-50.
- Place: task.previous; Runtime Access to Requirements, Hints, and Metadata; lines 2033-2045, 6705-6865.

## P37-30. Functions that split and join arrays (X-257, A25)
- What it is: the standard library's functions that cut arrays into pieces, pair them, and gather them back.
- Law: `range(n)`: integers `0..(N-1)`, n >= 0 (11061). `transpose`: M*N to N*M; rows of unequal length raise an error
  (11129). `cross`: "each element in the first array is paired with each element in the second", length `M*N` (11183-
  11185). `zip`: element-wise pairs; "The input arrays must have the same lengths or an error is raised" (11237);
  `unzip` is its inverse (11325). `chunk(array, n)`: "splits the array into consecutive, non-overlapping arrays of *n*
  elements. If the length of the array is not a multiple *n* then the final sub-array will have `length(array) % n`
  elements"; n "Must be > 0"; the array may be empty (11468-11475). `flatten`: concatenates in order, "not recursive",
  "not deduplicated" (11532). `select_first`: left-most non-`None`, a default if given, otherwise "an error is raised"
  for an empty or all-`None` array (11599). `select_all`: removes `None` values, order kept (11729). `collect_by_key`:
  groups values by key "Rather than causing an error (as would happen with `as_map`)"; key order is the order of first
  occurrence, value order the order of occurrence (12197-12199). `contains` tests membership (11384).
- Sizes: none stated beyond the length laws.
- Conditions: empty inputs return empty results for range(0), transpose, cross, zip, unzip, flatten, select_all.
- Cannot do: as quoted for errors.
- Depends on: P37-19 (scatter over the pieces).
- Place: Array functions; lines 11055-11776, 12191-12252.

## P37-31. Namespaces, imports, fully qualified names, and formally defined subworkflow outputs (X-257, A25)
- What it is: a document holds "A maximum of one `workflow` definition" (3993); the user gives the engine a "primary"
  file and the input values; a workflow in it is "top-level" and workflows it calls via imports are "subworkflows"
  (3995-3997). "complex workflows that consist of multiple subworkflows must be defined in multiple documents because
  each document is only allowed to contain at most one workflow" (4277). Every import gets a unique namespace, by default
  the file name without `.wdl`, or `as <identifier>` (4283).
- Law: import URIs: at least `http://`, `https://` (`file://` deprecated); without protocol, "relative to the location
  of the current document"; a leading `/` is relative to the root of the file system of the primary file (4307-4322).
  Imported structs are copied into the importing document; same-name structs are allowed "so long as they are all
  identical" (same member names and types "in exactly the same order"), otherwise one must be aliased; the engine keeps
  "mappings between structs in different namespaces" and coerces between aliases (4326-4457). Enums likewise; two
  enums of one name are compatible only with the same type parameter and choices "exactly" matching "including the
  order", else an error (4470-4487). Fully qualified names: calls `<parent namespace>.<call alias>`, inputs and outputs
  `<parent namespace>.<name>`; "left-associative" (7040-7048); a call into another namespace uses the task's or
  workflow's fully qualified name (7050). The exhaustive table of names in the example (7230-7266): call inputs are not
  accessible ("No*") unless the workflow allows nested inputs. Outputs: a top-level workflow without an output section
  has no outputs, though an engine may allow returning all call outputs (7276); "If the `output {...}` section is
  omitted from a workflow that is called as a subworkflow, then that call must not have outputs", for three reasons:
  "the same interface when calling subworkflows as when calling tasks", callers can "find out exactly what outputs the
  call is creating", and nested outputs get "a simple fixed name rather than a long qualified name like `a.b.c.d.out`
  (which is liable to change if the underlying implementation of `c` changes" (7278-7282).
- Sizes: one workflow per document (3993).
- Conditions: version rule for imports in P37-16 (4281). Cannot do: as quoted.
- Depends on: C37-53 (scopes).
- Place: WDL Documents; Import Statements; Import URIs; Importing and Aliasing Structs and Enums; Fully Qualified Names;
  Workflow Inputs and Outputs; lines 3993-3997, 4275-4492, 7038-7282.

## P37-32. allow_nested_inputs: who may set which call input, and the setting propagating down (X-257, A25)
- What it is: "the user typically is only allowed to specify values for the inputs defined in the top-level workflow's
  `input` section. However, setting the `allow_nested_inputs` hint to `true` specifies that the execution engine is
  allowed to let the user set the value of some call inputs at runtime" (7301). Reserved workflow hints need not be
  supported, "but if it does support a reserved attribute it must enforce the semantics" (7294).
- Law: "A call input value is eligible to be set at runtime if it corresponds to a subworkflow or task input that has a
  default value *and* its value is not set explicitly in the call's `input` section" (7303); the table (7700-7705): no
  default: must be specified in the call, never overridable; default and `false`: not overridable; default and `true`:
  overridable. "Setting `allow_nested_inputs` to `false` in a workflow has the effect of also setting it to `false` in any
  nested subworkflows called by that workflow" (7373). "It is not allowed to *override* a call input at runtime, even if
  nested inputs are allowed" (7801). "There is no mechanism for the workflow itself to set a value for a nested input
  when calling a subworkflow" (7803). When the hint is `false` and the user gives a nested value, the engine "may refuse
  to execute"; if it runs and ignores the value "it should show a warning" (7305).
- Sizes: none stated.
- Conditions: the old behaviour (leaving required inputs to run time) and setting it in `meta` are deprecated, removed
  in WDL 2.0 (7707-7709). Cannot do: as quoted.
- Depends on: C37-49, P37-31.
- Place: Reserved Workflow Hints; allow_nested_inputs; Computing Call Inputs; lines 7291-7415, 7692-7845.

## P37-33. Hints never cause failure; short tasks may be batched or put on preemptible machines (X-257, A25)
- What it is: hints "provide additional context that the execution engine can use to optimize the execution of the
  task. The execution engine may also ignore any hint for any reason. A task execution never fails due to the inability
  of the execution engine to recognize or satisfy a hint" (6317); likewise for workflows (7288); workflow hints "must have
  literal values; expressions are not allowed" (7290).
- Law: reserved task hints (6389-6528): `max_cpu`, `max_memory` ("expects to use no more than", same specification as
  the requirements); `disks` (one spec or a map per mount point; "HDD" and "SSD" recognised); `gpu`/`fpga` (minimum
  count or a model specification); `short_task` (default `false`; `true` "indicates that that this task is not expected
  to take long to execute, which the execution engine can interpret as permission to optimize the execution of the
  task. For example, the engine may batch together multiple `short_task`s, or it may use the cost-optimized instance
  types ... `preemptible` instances on `GCP` and `spot` instances on `AWS`", 6434-6436); `localization_optional` (see
  P37-24); `inputs` and `outputs` per parameter, dotted keys for struct members. Compute environments: a `hints` value per
  platform (aws, gcp, azure, alibaba) in which reserved hints "are allowed to override the values specified at the task
  level" (6532-6552). Guidelines: "Hints must not be interpreted as requirements"; "A hint must never be required for
  successful task execution"; ask whether another hint is needed; "Use the simplest value possible"; engines should agree
  on common names (6561-6568). The `hints` type cannot be nested (6323).
- Sizes: example values max_memory "36 GB", max_cpu 24 (6356-6357); aws instance_type "p5.48xlarge", gcp gpu 2
  (6544-6547).
- Conditions: as quoted. Cannot do: a hint guarantees nothing.
- Depends on: P37-27 (requirements), C37-50 (run-time override).
- Place: Hints Section; Reserved Task Hints; Compute Environments; Conventions and Best Practices; Workflow Hints; lines
  6313-6568, 7284-7290.

## P37-34. Inputs passed as environment variables, escaped by the engine against command injection (X-257, A25)
- What it is: an input or private declaration with the `env` modifier is "available at runtime directly from the
  environment" rather than interpolated into the script, and still usable as `~{FOO}` (4952-4961). Purpose: "in some
  cloud environments, any code run within a task is given the same identity and permissions as the node ... A bad actor
  could construct a string to pass into a task which then performs a privileged operation as the node's identity ...
  this can happen **even if** only validated workflows are allowed by the execution engine" (5028-5031); example input
  `"\nwget bad-script.sh && eval bad-script.sh"` (5051); "As workflows become dependent on other community generated
  workflows and files, it becomes quite easy to generate a source of an attack" (5054).
- Law: "When a value is declared with the `env` modifier, it becomes the execution engine's responsibility to escape the
  string thus preventing any sort of interpolation. Functionally, using an environment variable is the same as first
  escaping the string of any special characters and then wrapping it single quotes" (5056), i.e.
  `single_quote(escape(${variable}))` (5059). The engine serialises the value to a string (4963); evaluates it before
  injecting; in a container it is injected "into the container and not applied to the shell on the host" (4967).
- Sizes: none stated: "Engines may impose limits on the total length a single environment variable is allowed to occupy
  as well as the number of environment variables ... it is the engine's responsibility to provide clear documentation
  outlining what they are" (4964-4965).
- Conditions: as quoted. Cannot do: "mitigates this problem almost entirely" (5056), not wholly.
- Depends on: C37-52 (serialisation).
- Place: Environment Variables; String Escaping and Injection Prevention; lines 4950-5060.

