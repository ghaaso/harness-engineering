# Hand-back of S3b (step 3, carrying): the source archives of published systems

Session S3b (Fable), 10 December 2026. Brief: `research-tree/build/briefs/KIT-FINAL-STEP3-CARRY.md`. Nothing was run,
built, fetched or tried. Nothing is designed, chosen or judged.

## Files

- `research-tree/build/units/kit-final/transfer/CARRY-S3b.md` (1,816 lines, about 174 KB): the whole. It is
  `CARRY-S3b.part1.md` to `CARRY-S3b.part5.md` joined in order, byte for byte; the parts are kept beside it. A reader
  takes the whole or the parts, not both.
- This file.

## The three counts

Checked by a program over the accounts' entry headings, the whole file's "From" lines and its list (a): every id
found, none in both lists, none missing, none unknown; 56 blocks numbered without a gap, each with the brief's nine
lines.

| account | entries | carried | not carried |
|---|---|---|---|
| `ACC-AR1-published.md` (AR1-1 to AR1-28) | 28 | 28 | 0 |
| `ACC-AR2-published.md` (AR2-1 to AR2-22) | 22 | 22 | 0 |
| `ACC-AR3-published.md` (AR3-1 to AR3-34) | 34 | 27 | 7 |
| `ACC-AR4-published.md` (AR4-1 to AR4-11), partial | 11 | 11 | 0 |
| `ACC-AR5-published.md` (AR5-1 to AR5-32), partial | 32 | 31 | 1 |
| all | 127 | 119 | 8 |

The group has no old account, so the brief's command for dropped mechanisms had nothing to print. The entries of
`FIELD-PUBLISHED-SYSTEMS.md` are S5a's and are not counted here.

## The mechanisms: 56 (S3b-1 to S3b-56), by the first group each names

| group | mechanisms | count |
|---|---|---|
| 1 | S3b-1 to S3b-8, S3b-12, S3b-16, S3b-51 | 11 |
| 2 | S3b-11, S3b-15, S3b-47, S3b-50 | 4 |
| 3 | S3b-25, S3b-35, S3b-54 | 3 |
| 4 | S3b-42, S3b-52 | 2 |
| 5 | S3b-14, S3b-19, S3b-23, S3b-26 | 4 |
| 6 | S3b-17, S3b-24, S3b-46 | 3 |
| 7 | S3b-10, S3b-27, S3b-29, S3b-34, S3b-40, S3b-48, S3b-53 | 7 |
| 8 | S3b-18, S3b-20, S3b-21, S3b-22, S3b-32, S3b-38, S3b-44, S3b-55 | 8 |
| 9 | S3b-13, S3b-33, S3b-36, S3b-39, S3b-41, S3b-45 | 6 |
| 10 | S3b-37, S3b-43 | 2 |
| `new: invalidation and reuse` (S1's group) | S3b-28 | 1 |
| new: enforcement outside the model | S3b-30 | 1 |
| new: measuring the result | S3b-9, S3b-56 | 2 |
| new: one narrow interface between the parts | S3b-49 | 1 |
| new: when the plan is made | S3b-31 | 1 |

## New groups

None is named here. Five names of earlier sessions are used as a first group (the table above) and four more as a
second group: "the job's description kept apart from its running" (S3b-5, S3b-26), "how the kit's sizes are computed"
(S3b-14), "running unattended" (S3b-23, S3b-47) and `new: locating` (S3b-41, S3b-45). S1's two names are in backticks
as S1 wrote them; the others are plain.

## Which mechanisms rest on an account only

27 of the 56: S3b-4, 5, 7, 8, 12, 13 (the first genome system), S3b-18, 22, 25 (the workflow engine), and S3b-31,
37, 38, 39, 41, 42, 43, 44, 46, 48 to 56. Of the last group, all but S3b-31, S3b-38, S3b-41, S3b-46 and S3b-55 rest
wholly on the two partial accounts, whose archives the brief said not to open; those five also draw on entries of
the other accounts that were not opened. The other 29 blocks have at least one place opened here; in each, the marks
say which sentences.

## Places opened by this session

By `unzip -p` from the archives under `research-runs\kit-redo-2026-12-07\published-systems\repos\`, nothing unpacked:

- halvade: `HalvadeOptions.java` 235-274 · `utils/ChromosomeSplitter.java` 226-245, 302-313, 383-448, 460-495 ·
  `hadoop/mapreduce/DnaGATKReducer.java` 38-56 · `GATKReducer.java` 76-114 · `VCFCombineReducer.java` 55-75 ·
  `utils/HalvadeFileUtils.java` 94-112 · `tools/AlignerInstance.java` 92-134 · `HalvadeResourceManager.java` 70-120,
  129-143.
- adam: `ds/OutFormatter.scala` 36-72 · `ds/GenomicDataset.scala` 578-596, 770-835, 893-917, 2905-2930, 3020-3066 ·
  `docs/algorithms/joins.rst` 1-30 · `docs/benchmarks/algorithms.rst` 7-25 · `docs/api/joins.rst` 15-30.
- aiida-core: `engine/utils.py` 241-289 · `engine/runners.py` 322-381 · `engine/persistence.py` 60-100, 150-174 ·
  `engine/processes/calcjobs/manager.py` 232-252 · `engine/processes/launcher.py` 60-125 · `engine/transports.py`
  85-143 · `engine/processes/process.py` 554-600 · `brokers/zeromq/queue.py` 55-80 · `brokers/zeromq/server.py`
  628-644 · `brokers/rabbitmq/tasks.py` 296-334 · `engine/processes/workchains/restart.py` 262-345, 379-414 ·
  `orm/nodes/process/process.py` 41-100.
- Biomni: `biomni/agent/a1.py` 1444-1469, 1519-1526, 1576-1600 · `biomni/model/retriever.py` 28-40.
- coscientist: `simple_implementation/coscientist.py` 25-91.
- BioDiscoveryAgent: `tools.py` 583-606, 689-707, 762-806, 855-866, 905-945, 960-986.

In the repository: `FIELD-PUBLISHED-SYSTEMS.md` lines 108-129 and 256-301 (its entries A4 and C2); the block headings
of `CARRY-S2.md`, `CARRY-S3a.md` and `CARRY-S5b.md`; the head and the hand-back of S5b for the form.

## What the opening found (each is written where it is used)

- The old account's count from the paper, 1,261 pieces for 59 or 64 tasks at once, is what a rule left in comments
  gives by the amount of data (50 x 1.68 x 15 = 1,260). The live rule gives 1.845 pieces per slot with a floor of
  26: 108 at 59 slots (S3b-1; list c, row 1).
- The second genome system's wait at a time limit takes the clock's time for the time elapsed, as its account's
  reader said: a program that has not yet exited when its output ends is destroyed and counted as a success
  (S3b-47).
- The third agent system's stop "after two corrections" does not fire on its own corrections: the count looks in
  model messages for a phrase that the correction, a user message, carries with another first letter (S3b-30).
- The workflow engine waits for a child by event and by a poll every 60 s; the paper says no polling (S3b-26; list
  c, row 7). Its retry function's own defaults are 10 s and 5, the configuration's 20 s and 5 (S3b-23).
- The batch-choosing agent's critic is called with the proposer's own model; the old account has "a second model"
  (S3b-35; list c, row 9).
- In the first genome system the counter of pieces in the cut by load is raised in one branch only, and the
  six-thread setting of the tail option applies on the slower path whatever the attempt (S3b-3, S3b-10).
- The first agent system's recorded counts sum to exactly 20 answers of the harness per run for each model and each
  file, which agrees with its account's script counts (S3b-30).

## What could not be done

- The archives behind `ACC-AR4` and `ACC-AR5` were not opened (the brief). Their laws and sizes are carried as the
  accounts give them. One line of `ACC-AR5` that its reader flags "as written" (which snapshots are stored for the
  vote) could therefore not be checked and is quoted as it stands (S3b-53).
- What those two accounts never wrote is not carried by anyone: a third system announced in `ACC-AR5`'s table
  (aizynthfinder), two of the three systems of `ACC-AR4` (chemcrow, robin), and how the first system's meetings are
  composed into a run. `ACC-AR1` read 18 of the 721 members of one archive. List (a) names all of it.
- Blocks of other sessions are pointed at by their headings only; none was opened. The carry files of S1, S4a, S4b,
  S7 and S8a were not read beyond their group names, and S5a's, S6a's, S6b's and S8b's did not exist yet.
- The paper-side accounts of the same systems (`ACC-P08`, `ACC-P11`, `ACC-P12`) were not opened; where a block says
  what a paper has, it rests on the code account's own words or on S5b's heading.
- The token spend was not counted from the transcript. By my own reckoning it is about 3 M, most of it cached
  reads, in 12 messages; such reckonings run low.

## For the join

- Every block has the brief's nine lines with the brief's labels; a mark such as [opened] stands inside the line.
- "Group:" gives the first group, then "Also ..." (or, twice, "It is R1 of the record's section 2.2"). S3b-45 names
  "9 (a) and 9 (b)". New groups are other sessions' names, spelt as they spelt them.
- The five lists are under `## Part 5`, headed `### (a)` to `### (e)`.

DONE S3b carried=119 not_carried=8
