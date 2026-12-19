# Hand-back of reader AR1 (step 2, kit final design, 10 December 2026)

Account: `research-tree/build/units/kit-final/accounts/ACC-AR1-published.md`. Field: published systems. Packet: X-093
adam, X-094 halvade (source archives under `research-runs/kit-redo-2026-12-07/published-systems/repos/`), read member by
member with `unzip -p`, never unpacked.

## Texts read

- X-094 halvade: 187 members. Read 55: 50 whole (6,796 lines), 5 in part (2,575 lines, about 1,200 read line by line).
  The architecture of the system is covered: driver and job chain, resources, region cutting (three cutters),
  partition, sort and group, map-side streaming into the aligner, reduce-side tool chain, retry behaviour, locks and
  shared memory, two-pass barrier, combine job, upload tool that cuts the input. 22 entries (AR1-1 to AR1-22).
- X-093 adam: 721 members. Read in part: 18 members, about 2,500 lines (the algorithm, join, pipe, benchmark and
  architecture documentation pages; the pipe, sort, co-partition and bounds code of `GenomicDataset.scala`; bins,
  partitioner, in- and out-formatters; the shuffle region join; the head of the broadcast join). 6 entries (AR1-23 to
  AR1-28).

## What could not be done

- The window passed the reader's line (the hook reported 292 K against the brief's 200 K) while X-093 was being read;
  the entry in hand was finished and the reading stopped.
- X-093 not read: `ADAMContext.scala` (4,579 lines: loading, projection and predicate pushdown, partitioned storage),
  the code of duplicate marking, local realignment and recalibration, `RepairPartitions.scala`, `GenomicPartitioners.scala`,
  `ReferencePartitioner.scala`, `ParallelFileMerger.scala` and `FileMerger.scala` (the join of output shards),
  `NonoverlappingRegions.scala`, the rest of `GenomicDataset.scala` and `TreeRegionJoin.scala`, the command-line members,
  `docs/architecture/stackModel.rst` and `schemas.rst`, the other API and deployment pages. A successor should start
  there; AR1-28 holds the documented form of the three stages, not their code.
- X-094 not read: the tools' command builder, the other aligners' wrappers, merge-bam and count reducers, the AWS
  classes, the launcher script (listed in the account).

DONE AR1 texts=2 entries=28
