---

# The five lists

## (a) Entries not carried

67 entries, in seven groups, each with its reason. An entry listed here appears in no "From" line above.

1. **Coupling between running tasks and placement inside one machine** (analysis beside a running simulation,
   channels through memory, tasks that must start in step). The kit has no talk between running workers
   (`TRANSFER.md` group 10) and no layers of one machine to place a manager in. Six: P38-9 (a sub-graph run in situ
   over MPI), P38-76 (barrier stages), P41-2 (where the manager sits relative to the machine), P41-3 (the methods
   of data access a manager must place data for), P41-4 (in situ and in transit analysis), P41-5 (hybrid workflows
   on unlike infrastructures).
2. **Faults, settings and hardware of one system with no counterpart on the kit's side.** Fourteen: P38-13
   (inheritance of catalogues), P38-15 (a transfer end-point's failure case), P38-21 (slot partitioning and CPU
   affinity), P38-47 (a container's memory overhead), P38-58 (regions of the heap), P38-59 (re-replication of cached
   blocks), P38-69 (resource profiles meeting in one stage), P38-78 (sizes of thread pools), C37-39 (custom hardware
   resources assigned by address), C37-45 (memory caps for Python at the driver), O2b-37 (replication of data by a
   tree copy), O2b-38 (rebalancing of memory), O2b-39 (named data sets shared between clients), O2b-41 (restarting
   and retiring workers).
3. **Query planning inside one engine** (join strategies, pushdown, statistics, stream semantics). The field is that
   of the database engines (group S7); the laws and sizes stay in the account. Fifteen: C37-17, C37-18, C37-19,
   C37-20, C37-23, C37-24, C37-25, C37-26, C37-27, C37-31, C37-34, C37-41, C37-43, C37-48, P39-51. For the join
   with S7, three of them hold rules of its kind: C37-17 and C37-19 (an approximate filter decides what is read,
   and the exact test is always kept after it); C37-26 (a better estimate costs one more scan).
4. **The storage engine of a record.** Three: O2-15 (a table of attributes against one JSON column), O2-16
   (reachability stored against computed on demand), O2-17 (query builder, programming interface, plug-ins,
   migrations, tests). O2-16's sizes are in table (b) and are used in S2-36; they bear on `TRANSFER.md` section 9
   question 4 (what reachability over the map costs).
5. **Surveys of products, and statements with no law or size of a mechanism.** Thirteen: P38-44 (other systems named
   in related work), P39-57 (portals of the life sciences), P39-61 (what a workflow abstraction gives), P39-77 (the
   principles of a standards project), P41-7 (steering by a person: "still a major challenge"), P41-8 (service
   catalogues), P41-25 (why systems multiply), P41-30 (the timing of adoption), P41-39 (monoliths accrete), P41-41
   (what a workflow system is for), P41-42 (kinds of workflow), P41-43 (a facility's answer to proliferation), O2b-1
   (the authors' frame of properties).
6. **Updates of one platform and facts about its community.** Ten: P39-74 (versions of a standard), P39-78 (job
   destinations; the rules are not given), P39-79 (the layout of one public server), P39-80 (workflows scheduled in
   the background), P39-84 (versioned tool profiles), P39-85 (exploratory work turned into a workflow), P39-87
   (scale of use), P41-48 (a federation of servers and reserved capacity), P41-51 (a linear history view), P41-52
   (governance).
7. **Written for human readers and authors; the authors' own hypotheses, not measured.** Six: O2b-5 (statements
   classed by the knowledge a reader needs), O2b-6 (technical parts moved behind a name), O2b-9 (scripts and
   notebooks), O2b-13 (containers made at publication), O2-42 (handlers at start, success and error), O2-45 (the
   languages of rule bodies).

## (b) Plain facts and limits that are not mechanisms

All [account] unless marked. A default is a configured value, not a measurement.

| fact | value | place |
|---|---|---|
| fixed overhead of a grid job; least job length advised | 60 s or more; 10 minutes | X-243 lines 26-33 |
| overhead of the manager per task | HyperQueue about 0.1 ms [opened]; Dask about 1 ms [opened]; Parsl 3.47, 6.87, 9.83 ms by executor [opened], two other systems 11.72 and 16.19 ms | `hyperqueue\faq.md` 49; `dask-futures\text.txt` 72; `parsl\text.txt` 206 |
| throughput of one scheduler | Flux depth 1: 10 jobs/s [opened]; central schedulers "capped at tens of jobs/sec"; a system on a database 4 tasks/s; AiiDA about 35,000 processes an hour | `flux\text.txt` 145; old account A8, A7; X-237 line 615 |
| largest counts of workers on one manager | Parsl 65,536 on 2,048 nodes and 262,144 on 8,192 (bounded by the allocation); a central-scheduler system 8,192; a database system 1,024; Work Queue's status example 4,873 | old account A7, A2 |
| connections a database allows | 100 by default, which bounds AiiDA's workers | old account A9 |
| a machine's own launcher | 1,000 concurrent applications per batch job, about 100 in effect for short tasks; 8 units a node by ssh; one launch process per task fails above 16,000 | old account A5 |
| a machine of 1.6 million cores | failures at about 1,500 small jobs at once; 3 to 5 thousand after tuning | old account A8 |
| HTCondor per remote resource | 10 job managers; 1,000 submitted jobs (as of 8.3.5) | X-243 1306-1339 |
| cap on results collected at Spark's driver | 1 g; the job is aborted above it | X-261 220-230 |
| bounded queues | Spark listener 10,000 events (dropped when full); epoch backlog 10,000 (the stream stops) | X-261 2659-2713, 5006-5010 |
| pool of connections of a Dask client | 512 | X-241 800-872 |
| files listed in a Snakemake job script | at most 100, else none | X-246 1421 |
| nesting of Snakemake input functions | 10 | X-246 96-97 |
| bounds of a Nextflow agent | 20 iterations; 120 s a request; 32 KB of tool output inline; 1 h for its connection; skills 64 files or 256 KB in the key | X-245 ag:381-413, 490 |
| Ray's control store | stalled at 50 million tracked tasks without flushing | old account A13 |
| idle time before a worker leaves | Work Queue and TaskVine workers 15 minutes; their factory 300 s; HyperQueue 5 minutes; Spark executor 60 s | old account A1, A2, A3; X-261 3093-3213 |
| heartbeats and time-outs | Spark 10 s and 120 s; TaskVine 300 s and 30 s; AiiDA two missed in a row [opened], interval not given; Spark Connect 60 s and 20 s | X-261 2184-2199, 3250-3409; old account A1; `aiida-engine\text.txt` 912-914 |
| waits | Spark locality 3 s; backlog before more executors 1 s; forced garbage collection 30 minutes; exclusion of a failing executor 1 h | X-261 2588-2621, 3093-3213, 2090-2130, 2759-2871 |
| counts of retries by default | Spark task 4 in a row, stage 4, flow 2; HyperQueue crashes 5 [opened]; WDL, Dask, Parsl 0; TaskVine without limit | X-261 2983-3049, 4675-4679; `hyperqueue\jobs_jobs.md` 431-436; X-257 6163-6167; old account |
| speculation defaults in Spark | off; multiplier 3; fraction 0.9; interval 100 ms; least run time 100 ms | X-261 2873-2956 |
| Cromwell's example settings | cached results older than 90 days filtered; block lists live 1 to 2 hours | old account A15 |
| checksum in place of a time stamp in Snakemake | for inputs up to 1 MB | X-246 1326-1328 |
| building Snakemake's graph | 0.2 s and 2.88 MB for 11 jobs; 60 s and 1.1 GB for 90,000 | X-247 1170-1171 |
| Colmena's delays | launch 1,015 ms; interpreter start 100 s; inference worker ready after a median 3 minutes | X-238 246, 281-283, 324 |
| DeepDriveMD's overhead in the staged form | 254 to 376 s a run, 310 s on average | X-239 327-353 |
| Decima | under 15 ms a decision; about 5 s a training iteration | X-248 842-843 |
| Toil's run | 19,952 samples; about 32,000 cores; 90 h; 368,000 jobs; 1.30 dollars a sample; 2.5-fold cheaper on machines that can be taken away, with over 2,000 terminations | X-258 408-482 |
| Ray, resources declared per task | cost down 4.5 times; 18 times with machines that can be taken away | old account A13 |
| variability of shared cloud machines | response times by factors of 4 and 2; network 1.7; I/O 2.7 | X-250 L626 |
| AiiDA's record store | 7,318,371 nodes; a JSON column 25 times smaller than the attribute table and 1.5 times smaller than the raw files; one query 75 times faster in total; stored reachability 226 million rows and 200 GB for one million nodes, on demand about twice as slow | X-237 487-531 |
| Pegasus in use | about 1.5 million workflows and 1.2 billion jobs since January 2013 | X-254 348-353 |
| one study of CyberShake, as printed | the text: 1,144 locations, 739 hours, about 22,000 jobs; its Table 1: 1,132 sites, 716 hours, 21,912 jobs (they differ as printed) | X-253 1031-1045, 1087-1109 |
| Galaxy's main server (2018) | 245,000 jobs a month by 20,000 users | X-259 L354 |
| releases | Pegasus about every 9 months; Galaxy every four months | X-254 281-283; X-259 L360 |
| growth of genomic data | doubling every nine months | X-250 L86 |

**Gaps in the texts themselves** (for the join's list of what was never read): X-244 (the Pegasus reliability page)
is a saved "Page not found" and holds nothing. X-254 lacks printed page 5 (sections 4.1 and 4.2 and the start of 4.3,
on clustering). X-249's Table 1 lost its marks, so which system has which feature cannot be read. Of X-248 only
section 7 is in the accounts (sections 1 to 6, 8 and the appendices are not). Of X-246, lines 1837 to 2206 (the
checkpoint section, rule inheritance, MPI support and others) were read in an earlier round and are not in these
accounts. Toil's supplementary notes, which hold its design, are not on disk. The formula of Spark's back-pressure
controller and the capacity formulas of Work Queue and TaskVine are not in the texts read. O2-15's bar labels and
O2-50's panel order are as the extraction gives them and were not opened.

## (c) Statements of `TRANSFER.md` that these accounts contradict or sharpen

| # | `TRANSFER.md` lines | what it says | what the accounts add | here |
|---|---|---|---|---|
| 1 | 639-642, 645-650 | one scheduler about 10 jobs a second; nested ones "23.5 and 48 times more"; "A program makes thousands a second" | The 10 a second is Flux on a real ensemble, where nesting gains "an order of magnitude" [opened]. The 23.5 and 48 times are from another test, with jobs that exit at once (370 and 760 a second, over a base of about 16 [mine]). The ceiling depends on the cost of one decision: 4 a second for a centre on a database and about 10 for AiiDA's engine, against 10^3 to 10^6 in memory | S2-19 |
| 2 | 658-660, 1226-1228 | "hungry while waiting tasks are fewer than the larger of 10 and twice the workers"; outliers "cut off and retried ... a lap rule" | The source gives two tuning values (a minimum of 10; a factor of 2 times the workers) and not how they combine [opened]. The cut-off is a multiplier of the average task time, 2 in the example, and it is off by default [opened] | S2-23, S2-11 |
| 3 | 390-404 | the lap "is a multiple of the measured time of that kind of place"; "No figure can be derived" | One system's rule in full: 3 times the median, only after 0.9 of the kind have finished, with a floor, and a fixed threshold for kinds with few tasks. A figure still needs the spread of times | S2-11 |
| 4 | 395-396, 1294 (row 3) | found work added at once, or held for the next round with preparation closed | A third form: change only at points declared beforehand, with an explicit close for an open set. And a size for what a barrier costs in the field (up to 1.8 times) | S2-42, S2-8 |
| 5 | 741-743 | a place equal to one already done is not run; "Needs keys made from content" | The contents of the key for a model step; reuse needs key, result still present and valid exit, all three; one system does not notice a changed output [opened]; equal calls made together all run; a replay is not a reproduction, so reuse and variants want the same place | S2-28 |
| 6 | 845-847 | "2.5-fold, despite over 2,000 terminations (C5) [account]" | The same figure with its place (X-258 lines 408-410) and its condition (the cost per sample rose at the largest size) | S2-35 |
| 7 | 1245-1248 | Parsl: "three executors, each for a range of task length and machine size"; "use up 23.6 % for a 9.9 % longer run" | Opened: 68.15 % to 84.28 %, and 301 s (the 331 s on the account). The guide's inequality signs are lost in the copy. The cache key differs between the paper (name, body hash, arguments) and the current guide (name and arguments) [both opened] | S2-22, S2-5, S2-28 |
| 8 | 1230-1233 | "waiting is by event" (A9, a particular) | Measured in AiiDA 1.0: three times faster than polling on 400 work chains | S2-27 |
| 9 | 1253-1255 | "a place is not started in a slice of the token window too short for it" | The field's rule has two numbers: a request at the usual time and a cap at the longest (10 and 35 minutes in its worked case) | S2-35 |
| 10 | 1298 (row 7) | what one request carries: one place, or a collection | The field's law for it: overhead at most a tenth of the work (60 s against 10 minutes), cluster size against the cost of recovery; gains stated in two texts of one system ("over 90%", "as much as 97%") | S2-4 |
| 11 | 216, 311-320 | Q14 unknown; width p from the meter | The pilot pattern says what Q14 decides: whether the kit can be its own inner launcher or stays in the field's case of a job per task | S2-12 |
| 12 | 667-668 | a map of control measured per kind of job | The field's forms: each component alone and then together; overhead as idle time with free capacity; utilisation; and the observer's own cost and bound | S2-26 |
| 13 | 1302 (row 11) | who draws the borders: a planner, or a program by rule | A third way: a model writes the rule that cuts and a program applies it ("synthesizing the decomposition function") | S2-9 |
| 14 | 576-579 | passing losers kept and put in "one swap at a time" | A swap changes what consumers read unless the interface part is equal; the field runs every consumer again on a mismatch | S2-16 |
| 15 | 1241-1242 | "a place sent to a worker without the prefix pays the read" | In the kit the "node" is an exact text that no worker owns, so the field's queue at a node has no counterpart; what remains is the first write and the lapse after 5 minutes | S2-29 |
| 16 | 673 | nesting of dispatchers is not needed | Holds at the kit's sizes for a centre in memory; the margin shrinks to one order for a ledger written as a database row at every change of state | S2-19, S2-36 |
| 17 | 1221-1255 | section 4.5, the laboratory software | By the map, 19 of the 50 mechanisms of the old account were absent from the transfer record or a pointer only: A7-007, A7-008, A7-009, A7-010, A7-016, A7-017, A7-022, A7-023, A7-031, A7-037, A7-038, A7-040, A7-041, A7-042, A7-045, A7-046, A7-050, A7-051, A7-052 (the rows the command of the brief prints). All 50 are in From lines here | all |

## (d) New places where two mechanisms compete

| # | the place | the mechanisms | what would settle it |
|---|---|---|---|
| N1 | a request that is slow | a second start at a lap (S2-11) / declared dead at a time-out and issued again (S2-34) | whether a sent request can be stopped and what a stopped one has cost; the spread of times per kind of place |
| N2 | a place that failed | the ladder of counted retries with growing waits (S2-30) / the class raised at the retry (S2-31) / one or two tries and then discard (`TRANSFER.md` group 3 point 4) | the split of failures into transport and failed check; faults found later by the number of tries and by class (Q8) |
| N3 | the end of a round | a barrier, with preparation closed (`TRANSFER.md` group 2 point 5) / no barrier, the next starts as each ends (S2-8) / change only at declared points (S2-42) | the spread of place times; the share of places found during a round and at how many points |
| N4 | what one request carries | a cluster sized by the overhead (S2-4) / pieces re-cut from measured sizes (S2-32) / one place a request (groups 3 and 4) | Q3; whether places written in one request fail together |
| N5 | opening what a worker needs | by a program's rule before the request (`TRANSFER.md` group 9 a) / by the worker's own call during a loop (S2-38) | tokens per landed place for workers of one request on a wider prefix against loop workers on a narrow one (Q6, Q7); the share of misses |
| N6 | reuse and variety | a stored answer for an equal key (S2-28) / several unlike attempts at one place (`TRANSFER.md` group 4) | whether the key carries the variant's number; the hit share on real jobs |
| N7 | a kept spare put in later | the swap (`TRANSFER.md` group 4 point 6) / every consumer run again when what it read has changed (S2-16) | the share of second attempts that change the interface part |
| N8 | shares between the owner's jobs | by T^α with α near -1 (S2-24) / first come first served (the field's default) | whether a job's token total can be estimated before it runs (Q7) |
| N9 | the binding of a place to a model | fixed before the job from estimates (`TRANSFER.md` group 6 point 1 b) / from pass shares measured during the job (S2-25) / weak first and raised (S2-31) | Q8 per model and kind; how many places of one kind a job has |
| N10 | where and when the plan is made | one cut by a program before the work (`TRANSFER.md` group 1 point 2) / by levels, each when reached (S2-41) / a model writes the cutting rule and a program applies it (S2-9) | the share of changes that span borders and whether a program can find them (group S1) |
| N11 | the ledger | a record written at every change of state (S2-36) / a centre fast enough for the starts (S2-19) | timed writes of the ledger against W / Q13 |
| N12 | which side holds the buffer | ready work held ahead of the workers (S2-23) / results held ahead of the check, bounded (S2-21) | which stage is the bottleneck of a job (`TRANSFER.md` group 5 point 3) |
| N13 | a warm prefix | wait for it (S2-29) / start cold / keep it alive (S2-10, S2-22) | Q3, Q4, Q5; whether first requests sent together share one write |
| N14 | the worker for a chain of small steps | one request a step on a cached prefix (the task) / one held session (the actor) (S2-10, S2-33) | the weight of a cached read (Q3) against Q6 for coding workers |

## (e) What would have to be measured, cheapest first

None was tried. Each needs the owner's word before it is tried.

1. **To be read, with no run** (the product's pages, which `TRANSFER.md` Q14 also needs): whether the platform
   reports tokens by kind for each request to a program; whether a sent request can be stopped and what a stopped
   one has cost; whether output arrives as a stream, so that progress can be seen. Sizes S2-11, S2-26, S2-34.
2. **A few timed requests**, with `TRANSFER.md` section 6 item 2: whether a second request sent before the first has
   finished reads the first's cache write. Sizes S2-10, S2-29.
3. **`TRANSFER.md` section 6 item 1 (Q3)**: here it sizes S2-4, S2-5, S2-10, S2-27, S2-29 and S2-31.
4. **Timed writes of the ledger** by a program, no tokens: records a second, against W / Q13. Sizes S2-19, S2-36.
5. **From transcripts already on disk**, no new run: the split of failed requests into transport and failed check;
   the token total of a job against any property known before it ran. Sizes S2-30, S2-24.
6. **Q13 and the spread of times for each kind of place** (`TRANSFER.md` items 5 and 12): the lap, the time-out and
   the price of a barrier. Sizes S2-11, S2-34, S2-8.
7. **Q8 by model, by kind of place and by number of tries.** Sizes S2-25, S2-30, S2-31.
8. **Whether places written in one request fail together; the share of second attempts that change the interface
   part.** Sizes S2-4, S2-16.
9. **The share of places found during a round and at how many distinct points; the share of items that must be
   considered jointly.** Sizes S2-42, S2-1.
10. **The hit share of content keys on jobs that are run again.** Sizes S2-28.
11. **The tokens of one run of a standing test set.** Sizes S2-15.
