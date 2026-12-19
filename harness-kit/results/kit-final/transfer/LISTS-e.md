# Lists (e), all files

## S1

### (e) What would have to be measured, cheapest first

By a program on code and history already on disk (no model, no tokens; each still needs his word as an experiment):
1. The share of places that lie in exactly one output's slice, per repository (S1-17).
2. For the places of past multi-file changes: the pairs a ladder of cheap tests proves independent (S1-3, S1-4).
3. The share of call edges, and of changed places, that the map must mark "maybe": dynamic dispatch, names from
   strings, files that are not code (S1-15).
4. |affected(W)| over the map's size for the written places of past changes, by plain and by matched reachability
   (S1-9, S1-10), and the places missed at distance 1, 2, 3 (S1-12).
5. From past changes' diffs: the share of edits that are body-only against signature, field, class or import
   (S1-24, S1-29); the candidate, discovered and false-positive sets where a plan was recorded (S1-20).
6. Reads by last writer in three classes, on past multi-file changes (S1-8); shared accumulating locations per
   change (S1-5).
7. Co-change rules on the repository's own history: recall and precision at loose and strict thresholds (S1-30).
8. The time of the summary stage and of one query on the map (S1-10, S1-14).

By running code in a container (no model):
9. Places that no test executes; the tests that reach each place (S1-16, S1-19).

With model requests (tokens; the record's own list, section 6, with these added):
10. The start cost of a worker of one request and of a session, in tokens and seconds (S1-41; Q3, Q13).
11. Inclusiveness and S-Ratio of a model-made starting set on our jobs (S1-23, S1-20).
12. What selection loses among passing variants; how often a model-written check is right (S1-49).
13. The miss share of a look by a model on planted faults (S1-48; the record's Q10).

## S2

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

## S3a

## (e) What would have to be measured, cheapest first

1. **From the map alone, no model.** On real jobs: the number of disjoint pieces a cut gives, and the share of
   pieces whose reach meets another's at widths 2, 4 and 8 (S3a-2, S3a-6).
2. **From transcripts already on disk, no new run.** Tokens by kind per coding session (fresh, written, re-read,
   output), to set beside table 18 (S3a-8, S3a-28, list (c) row 1); the share of requests in a session that repeat
   an earlier call (S3a-30).
3. **The meter's delay.** The kit's own count of tokens per answer against the meter's reading over time: tau, and
   whether the own count can stand in for it (S3a-50, S3a-54).
4. **The time of one check and of one write per kind of place** (a_c and w): sizes S3a-33, S3a-44 and S3a-45.
5. **The spread of one setting's score over repeats** on the kit's own test jobs, before any two settings are
   compared (S3a-38, S3a-39).
6. **q with and without the piece's check in the worker's hands**, and the faults found later under each (S3a-9;
   list (d) row 3).
7. **A look told the outcome against a look not told**, on planted faults (S3a-55); a remake shown the failed
   attempt against one shown nothing (S3a-56; list (d) row 4).
8. **Whether one place's pass says anything about the next along a chain** (the independence S3a-33 needs; Q9).
9. **The share of proposals refused at landing for a stale read**, against how many proposals shared that read
   (S3a-1).
10. **Faults that belong to two places**: what fails joined and not alone, on the same checks (S3a-7).

## S3b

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

## S4a

## (e) What would have to be measured, cheapest first

None was tried. Each needs the owner's word.

1. **The running version** against the floors of list (b). One command, no tokens. Until it is known every
   mechanism with a floor is conditional.
2. **Whether a second single request reads what the first wrote** (Q5 for S4a-1): two `$.model.complete` calls with
   one static block marked for the cache, the usage fields read; again after more than five idle minutes (Q4);
   again with the model changed (the per-model cache of list (d), 1). A few tens of thousands of tokens.
3. **How each kind of token weighs on the meter** (Q3): the same calls in runs of one kind each, with the plan's
   limits read by `$.session.usage()` before and after; this also shows whether a program can read the meter and
   how late its reading is.
4. **How many single requests run at once and in a minute before one is refused** (Q14, Q1).
5. **Tokens by kind per request of one ordinary coding worker** (Q6, Q7): a `turn.step` handler that only logs. No
   tokens beyond the job. The first request's input is the always-loaded set of S4a-4.
6. **How this repository's own gates end and how long they take**: the `Hooks:` lines of a debug run: time per
   gated action, and the count of `failed to start`, `timed out`, `cancelled` (how often a gate here is open).
7. **Each gate's cover, by planted actions**: a shell write to a guarded file, a file named with `@`, a PowerShell
   command, a missing script, a hook made to time out; count what passes (Q10 by kind; S4a-24, S4a-25).
8. **A look by a model on planted faults**: the miss share and the time of the single-call form and of the form
   with tools (Q10; list (d), 3).
9. **Reads a worker made against the text it was given** (the record's measurement 14): from the tool events,
   with the shell and `@` routes counted or closed (S4a-16).
10. **Tokens saved and faults added by cutting tool results** before the model reads them (S4a-15).
11. **Single requests against a subagent on the same places**, tokens by kind and faults per place (the record's
    measurement 13, with list (d), 2).
12. **What a copy of the tree costs to make and remove here**, and how many pile up in a job (S4a-18).


## S4b

## (e) What would have to be measured, cheapest first

Nothing here was tried. Each needs the owner's word before it is tried.

1. **Read off, no run:** the usage page of sessions already open: the four kinds per model and the cache line. A
   figure of Q6 for each such session.
2. **One request:** `claude -p "hello" --output-format json`, the page's own test (`prompt-caching.md` line 305):
   which life the main bucket gets on this plan.
3. **Read, not run:** the reference page for mods (the default of `maxTokens`, a hook's time limit, sizes) and
   the API's pages for the minimum cacheable length and for the cached and the two write rates. None is in these
   accounts.
4. **The instrument:** one mod whose hook on each request writes the four counts, the model and the agent id to a
   file. After it every later run is measured at no further cost.
5. **Q5:** two bare completions with one static start above the minimum length and a breakpoint, seconds apart:
   does the second read? Then from a second session in the same directory, in another directory, on another model:
   where sharing stops.
6. The minimum cacheable length: one call under it, one over.
7. **Q3:** with 4 in place, runs of bare completions each almost all of one kind (reads; writes, by a new start
   each call; output), the plan's reading taken before and after, nothing else running.
8. Thinking tokens and elapsed time of a place-sized request at each effort level on each model (Q13; S4b-17).
9. Two fresh subagents of one definition, seconds apart: the second's first-request read (S4b-4).
10. A fork from a parent of known window: its first request's read; again after the fork has idled six minutes
    while the parent kept working (S4b-3).
11. How stale the plan's reading is: the program's reading against the tokens summed by 4 through a steady run.
12. More than 20 at once: the refusals; whether bare completions count against the 20 (Q1).
13. The tokens of each part of a fresh subagent's start in this repository, with and without `omitClaudeMd`.
14. Compaction against a restart from the record at one window size: tokens first, faults later.
15. The share of failures common to workers on one start (Q9), from any round's records.
16. Whether a burst of starts is refused or slowed on the plan (S4b-9).

## S5a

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


## S5b

### (e) What would have to be measured, cheapest first

By a program on what is already on disk, with no model and no tokens:
1. Rows of all-pairs reachability per node on the repository's own map, and the length of its chains (S5b-14).
2. The largest set of places whose reaches meet, on past jobs (S5b-7; the record's measurement 15).
3. The shares of the kinds of content (bodies, signatures, comments, tests) in the repository's text, in tokens
   (S5b-9).
4. How often equal request keys come again, within and across past jobs (S5b-13).
5. From past transcripts: hand-overs of a product through a window, per job and by kind (S5b-3); wakes of waiting
   sessions times their windows (S5b-15).

Small runs, each needing the owner's word:
6. The four weights of the meter (Q3), the record's first measurement; it sizes S5b-5, S5b-22 and S5b-31.
7. Whether the helpers of one workflow fan-out read the first helper's prefix: the cached-read count of the later
   helpers' first requests, with the hold on and off (S5b-38; Q5; v2's test step 1).
8. The time to hand out one request and to read one prefix (S5b-1; Q13).

On real places:
9. The pass share by kind of place and tier, and by number of tries, with the estimate of S5b-6 (Q8); it sizes
   S5b-22, S5b-26 and S5b-32.
10. How alike tries at one place fail: M variants, the table of joint outcomes, once on a shared prefix and once on
    different ones (Q9; S5b-20, S5b-26; competition 2).
11. The ceiling of a vote: the share of places whose most frequent variant, binned by behaviour, is wrong (S5b-20).
12. Whether a worker's "unsure" goes with being wrong (S5b-19).
13. Time against width for each kind of place, on a small sample; check slots per writer where the gain ends
    (S5b-31).
14. The share of failed places whose cause lies in the request, the map or the plan (S5b-28).
15. Faults found later per landed place, among places whose checks passed (S5b-4, S5b-21).
16. The spread between runs of the kit on one job (S5b-33).


## S6a

## (e) What would have to be measured, cheapest first

None was tried. The first three need no new run.

1. From transcripts already kept: the number of workers in flight over time against a Poisson count of the same
   mean, and the reads plotted by place and length against even reading (S6a-17).
2. From records already kept: tries per place before its pass, and faults found later by the number of tries
   (S6a-22; the record's measurement 8).
3. From transcripts already kept: the kinds of step in making a place, with each kind's share of the time and of
   the faults (S6a-33).
4. The pass share per try of attempts made on a right and on a wrong understanding: the gap that says how many
   tries can be afforded (S6a-22).
5. The share of failure marks that are false, per check (list (d), row 1; S6a-36).
6. The time of the first look against the time until the next write builds on the product, per kind of place
   (S6a-29).
7. Two criteria in one look against the same two in two looks, on planted faults: does the one look catch more
   than its stronger criterion alone (S6a-30).
8. Distinct faults found against the number of looks: does it follow n(1 − e^(-r/n)), and how uneven are the looks
   over the kinds of fault (S6a-11, S6a-13).
9. The share of places the first tier leaves for a stronger worker; the cell's is a tenth (S6a-32).
10. An attempt after a partial undoing against a fresh attempt, per token (S6a-34).
11. Like starts run in pools kept apart: the spread of outcomes across the pools (S6a-20; the record's Q9).
12. Whether a place's checks can be graded, and whether intermediates on the way to a right form score above a low
    bar (S6a-19, S6a-25).
13. The spread of times per kind of place (S6a-2, S6a-26; the record's measurement 12).

## S6b

### (e) What would have to be measured, cheapest first

1. From a log that already holds every request (no new run): the time of each place from start to landing, read
   for S6b-16's four signatures; the use of each stage (S6b-27); the per-request counts as signatures of faults
   (S6b-8).
2. The meter's delay and its points per minute at one known load (the record's measurement 6): S6b-20, S6b-17.
3. q and tokens per request for the same places at one request at once and at N at once: S6b-7.
4. Faults per place by position in a worker's life, and after an aborted attempt: S6b-37, S6b-12, S6b-43.
5. Pass share and tokens per place by tier and kind of place, with how each tier weighs (Q3): S6b-1 to S6b-4.
6. Faults per decision against decisions asked in one request (the record's measurement 11): S6b-9, S6b-10.
7. Planted faults by kind for each guard, and how often a guard goes dead unseen: S6b-28, S6b-29; the same place
   looked at twice by one model and once by another: S6b-31.
8. The share of places failing against the number in work at once: S6b-14, S6b-22.
9. The check's throughput against offered load, with and without redo: S6b-15.
10. The pass share at a place's own check against faults found later: S6b-25.
11. The same variants ranked by a small fast test and by a whole job: S6b-47.

## S7

## (e) What would have to be measured, cheapest first

None was tried. Each needs the owner's word before it is tried.

1. **Counts from the map, by a program; no tokens.** Nodes and levels of the tree; for a chosen distance along the
   edges and a chosen threshold, the list at each level for a sample of places (the kit's F_oc); items used from
   outside per node against the node's size (S7-1, v); items with very many users (clumps, S7-3, S7-13); the
   share of items with edges into more than one area (S7-28).
2. **Counts from transcripts already on disk; no new run.** For the places of one area, the overlap of their
   registered reads (S7-6's condition); reads of something not given, by distance, and their top 1 % by place
   (S7-1, S7-4); the outside items one place read (N_int, S7-15); pairs of places that read each other's written
   text, both ways (S7-25); landings per area per job (S7-12).
3. **The split of overhead from the same transcripts.** Tokens beyond the fresh input and the output, sorted into
   copies, moved between workers, and time idle or waiting (S7-15).
4. **A replay of a past job's uses of prefixes** through the farthest-next-use rule, plain LRU, LRU-2 and ARC,
   and against tau* (S7-20 to S7-23). A replay is an estimate and not a test.
5. **The platform's weights and lapse** (Q3, Q4, Q5; already first in the record's section 6). They size S7-6,
   S7-19, S7-20 and S7-23.
6. **Misses against the size of a summary at fixed openness, and against openness at fixed size** (S7-9; S7-17,
   d, with e0 of Q8 as the level to get under). Needs runs.
7. **Misses of M attempts over one cut against M attempts over M cuts** (S7-16). Needs runs.

## S8a

## (e) What would have to be measured, cheapest first

1. **From logs already kept, with no new run.** For every unit of a finished job's tree: its own tokens and time
   against the sums over everything below it (S8a-6); the tokens first given at each level and the ratio n rho
   between levels (S8a-3); the share of a place's elapsed time after its write (S8a-11).
2. **The read table.** From registered reads over several jobs: the table balanced (S8a-24); the power a of reads
   against distance, along the file tree and along the map (S8a-17); the ratio of reads inside a border to reads
   across it after balancing (S8a-19); the share of needs explained by kind (S8a-22). This is the record's
   measurement 14 with the correction and the fit added.
3. **The fixed core.** The share of places no job reads, against those read by some kinds of job only (S8a-23),
   from the same table.
4. **Waiting by level.** For a place, the time held at each level of the tree, against N_k / T (S8a-1), and the
   level that holds most of the waiting (S8a-8).
5. **The two exponents of a unit's cost.** How waiting at a unit falls and how what it holds ready rises as its
   capacity is changed (S8a-4); needs runs at several capacities.
6. **A view made by a walk.** Its misses per token against a view made by the opening rule, on the same places
   (S8a-20).
7. **Parallel paths before one stalls.** The ratio of use between two paths on the same leaves, and whether a fall
   in use comes before a stall (S8a-15).
8. **After a new cut.** The tokens to write prefixes again against what the lapse saves (S8a-21, S8a-14).
9. **Growth by use under a binding meter.** Whether two parallel areas tip into one, with and without a signal of
   need (S8a-12, S8a-13); it needs a run in which the window binds.

## S8b

## (e) What would have to be measured, cheapest first

By a program over what exists, with no model request:
1. The fan-outs of the map's tree as it stands, level by level, and the summaries read on one way down, against
   r/(e ln r) (S8b-8).
2. The spreads of the exact-edge score and of the likeness score over real lists of candidates (S8b-15).
3. The number of independent features left after decorrelating the feature vectors of a repository's places
   (S8b-12; it bounds S8b-17 and S8b-18).
4. The share of a job's places that are near-equal (above 90 % and above 99 % alike) to a place already done,
   and not equal (S8b-13, S8b-16).
5. From existing transcripts: how often each record entry was read again during its job, and whether a later
   job used it (S8b-21).
6. From existing records: the share of a job's places and faults that are of a kind met in an earlier job
   (S8b-33: whether memory across jobs can pay at all).

By a program with planted changes, still no model request:
7. The fault per increment of each updater of the map and of its summaries: one planted change of each kind and
   size, and whether the state moves by exactly that change; which kinds are never registered (S8b-4).

With model requests on real places:
8. The share of wrong children opened on a way down, by level and by fan-out (S8b-8, S8b-9).
9. For a summary a model wrote: its faults after n updates by increment against a rebuild (S8b-4).
10. For each look and each repair: the share of sound places it refuses or spoils, beside what it catches (the
    record's Q10 with the other column added) (S8b-39).
11. The joint table of what several weak looks miss, to tell the saturating law from the power law (S8b-31).
12. Faults found later, and length, of first-passing against later-passing attempts at the same place (S8b-35).
13. Wrong reuses against missed reuses at each threshold of likeness (S8b-16).
14. The pass share at each of the three tests in their order (S8b-37).

Over many jobs:
15. For each kind of place: the confidence of a stored rule and of a planning request on the same cases, and
    the count at which they cross (S8b-27).
16. Whether a mark set after the event selects as well as one set at the time; in the field the effect shows
    after months and not at once (S8b-22).

