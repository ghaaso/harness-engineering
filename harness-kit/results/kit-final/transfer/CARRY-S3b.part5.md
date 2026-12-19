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
