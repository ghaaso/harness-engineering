# Lists (d), all files

## S1

### (d) New places where two or more mechanisms compete (the record has eleven)

| # | the place | the mechanisms | what would settle it |
|---|---|---|---|
| 1 | the size of a piece and when it is cut | one block per slot (S1-2); more pieces than slots, cut beforehand (record, group 1); the outermost independent level (S1-7); split on demand after k start costs (S1-41); a measured order (record, group 7) | the start cost of each kind of worker in tokens and seconds (Q3, Q13) and the spread of place times |
| 2 | what kind of answer the locator gives | a proved superset (S1-9 to S1-11, S1-24); a ranking by likelihood (S1-12, S1-23, S1-30, S1-31) | the discovered set per job for each, on the same jobs; whether a round may admit discovered places |
| 3 | a shared accumulating location | in the spanning piece, first (record); as a reduction, last (S1-5); behind a forwarding form (S1-47) | whether any piece reads the combined result during the round; how many such locations a job has |
| 4 | who draws the borders (adds to the record's row 11) | own places of output slices (S1-17); owner or folder (S1-45); the file and its summary (S1-29); a planner (S1-42) | the share of places in exactly one slice; the share of a job's edits that are body-only |
| 5 | a closed set of places or a growing one (adds to row 3) | static: ordered beforehand (S1-32); dynamic: extended after each edit (S1-25) | the share of places whose kind of change is fixed by the request; the discovered set |
| 6 | which summaries a worker sees | by global reference count (S1-28); by distance from its place (S1-12; record 9 (a)); by rank against the request (S1-31); by cause (S1-27) | reads of what was not given, per rule, on the same places |
| 7 | a change that spans borders | one piece with both sides, first (record, device (i)); a forwarding form so both names hold during the round (S1-47) | whether the code admits a forwarding form; the cost of the removing step |
| 8 | finding the fault of a join (adds to row 6) | a whole check per join; a batch, then each failing check per piece (S1-46); interference by slices, no run (S1-18); suspects by slices (S1-19); every pair joined in the background (S1-43) | a check's time against the number of pieces; the share of faults that need two pieces |
| 9 | a piece that is stale or conflicts | merged by a model (v2); regenerated (S1-47); cancelled on a new revision (S1-38); restarted or suspended (S1-33) | the cost of one piece against the cost of holding or merging |
| 10 | the loop through a check (adds to row 4) | many rounds against a sound critic (S1-48); few tries, then discard (record, group 3) | the miss share of the check for that kind of place; faults found later by number of tries |
| 11 | how many variants | from the pass share (record, group 4); up to what the selector separates (S1-49) | the cases in which a right variant existed and was not chosen |


## S2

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


## S3a

## (d) New places where two mechanisms compete

| # | the place | the mechanisms | what would settle it |
|---|---|---|---|
| 1 | when a writer's reads are tested | before the write, on declared reach (S3a-6); at the write, on the versions read (S3a-1); after it, by merge and tests (S3a-5) | on the same jobs: the share of work refused at each point, and the tokens spent on work later refused |
| 2 | when a unit may start | all of a level, then a barrier of gates (S3a-4, P48-10); each unit as soon as its inputs have landed (S3a-4, A8-059) | the time pieces stand waiting at the barrier, against the faults the per-level gates catch |
| 3 | the piece's own check | in the worker's hands while it works (S3a-9); kept from the writer so that it stays an independent look (the record's group 3, point 3; S3a-42) | faults found later per landed place, and tokens, under each |
| 4 | what a remake is given | nothing of the earlier attempt (the record's reset; S3a-56); the earlier attempts with their test results (S3a-40); a tree of what was tried and how it scored (S3a-39); another's path (S3a-11: overwriting doubled) | pass share and later faults of remakes of the same requirement under each form |
| 5 | after a failed try | the same again; one or two tries, then discard (the record); a changed strategy or scope chosen by an advisor (S3a-16); a branch from a lower-scoring kept variant (S3a-37) | faults found later and tokens per landed place, by the path a place took |
| 6 | how many looks a place gets | a count computed from e0 and m (the record); a flag a planner sets from its reading of risk (S3a-18) | whether the planner's flag picks the places where later faults fall |
| 7 | who makes the plan, and when | a chain of planner models (S3a-21); one planning request for the whole graph (S3a-29); rounds, each planned from the last one's results (S3a-31); a program's cut (the record) | the share of a job's dependencies that cannot be known before the work; planning time against the slowest piece |
| 8 | slots of one kind | one pool (S3a-45: saves ((N - 1) / N)(1 - rho)); a partition per area (S3a-53) | how often one area's runaway holds slots, against the saving given up |
| 9 | spare writes | spent on the next place, started on a guess (S3a-32, S3a-33); spent on the same place as a second start (the record's lap rule) | q, and the spread of times per kind of place |
| 10 | two coupled changes | one hand; an orchestrating session with a helper for each (S3a-8: 1.18 to 1.58 times the tokens, no gain); in turn; one-request workers under a program (not measured there) | the fourth form measured on such pairs |
| 11 | which variant is kept | the first to pass (the record's row 1); every valid one in an archive, parents drawn by score and by few children (S3a-37) | whether a place's checks grade (a share passed) or only pass and fail |


## S3b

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


## S4a

## (d) New places where two mechanisms compete

Each: the place; the mechanisms, with where each holds; what would settle it. Nothing is settled here.

| # | the place | one mechanism | the other | what would settle it |
|---|---|---|---|---|
| 1 | which model a place goes to under a shared prefix | every place of an area on the model that wrote the prefix (the tree of prefixes; the cache is per model: S4a-3) | each place on the weakest model that passes it (the cascade: S4a-5; group 6, point 1b) | r and w per model (Q3); the share of places each model passes (Q8); the places per prefix |
| 2 | the form of a worker for one place | one request with no tools on a prefix the kit wrote (S4a-1): pays once, cannot read what it lacks | a subagent (S4a-8): can read, pays the always-loaded set and its window at each of n requests | the share of places whose needed text a program can list beforehand (misses counted: S4a-16); Q6 and Q7 for both |
| 3 | a look that gates | a program only (a command hook) | a model: the single call or the subagent with tools (S4a-29) | its measured miss share on planted faults of a kind no program covers (the record's row 10), and the time each adds per gated action |
| 4 | a gate that cannot decide | lets the action through (the platform's default; the work goes on with a broken gate) | stops the action (`onFailure`, a catch handler); not available at the four finishing events | how often each gate fails to decide (the debug log's endings) times what a missed refusal costs, against what a stopped pipeline costs |
| 5 | a place that fails at its worker's finish | back to the same worker with the reason, in the same window (the platform's built-in loop: S4a-30) | discard and make again from the work (group 3, point 4) | the record's row 4; here added: the platform bounds only refusals with no tool call between |
| 6 | how "no worker writes the user's files" is held | the write call answered by a program, the arguments taken as the proposal (S4a-28) | a copy of the tree per worker, merged afterwards (S4a-18) | and a third: writes refused before they run (S4a-20). Settled by the cover of shell writes (the copy covers them; the other two cover only the tools they match), the cost of a copy per worker, and what a worker does after being told a write happened that did not |
| 7 | where text a worker needs is put | into the cached start (paid at r from then on; changing it restarts the cache) | injected by a program at an event (S4a-14: fresh once, then re-read; 10,000 characters at most; the start untouched) | r and w (Q3); how often the text changes; its length against the cap |
| 8 | what a worker learns of its neighbour | the neighbour's side as fixed text before the work (group 1; S4a-14) | a message while both run (S4a-19: delivered means queued) | the record's finding stands; the platform adds that a program can count messages sent, queued and consumed |
| 9 | how a session waits | it is woken when the thing has happened (a monitor, a waking hook, a timer and a submitted prompt: S4a-32) | it looks again by itself at intervals | turns per wait times the window re-read at each (R1), against the forms' conditions (no monitor in a headless run; timers end with a reload) |
| 10 | the carrier of the kit's programs | settings hooks: a process per event, in every host, with `onFailure` (S4a-22) | functions in the host: no process per event, state in memory, model requests and timers, but skipped past 10 s and outranked or switched off by settings (S4a-38, S4a-40) | time per gated action from the debug log; which hosts the kit's workers run in; which abilities (S4a-1, S4a-5, S4a-28) the design uses |
| 11 | a worker whose window fills | it is ended before its auto-compact window and a fresh one takes over from the record (group 7, point 3) | it runs on through compactions steered by a program (S4a-13) | faults per place before and after a compaction, against the cost of a fresh worker's start (the write of its prefix) |


## S4b

## (d) New places where two mechanisms compete

Each: the place; the mechanisms; what would settle it. Nothing is settled here.

1. **What a worker is.** A bare completion (S4b-2), a fork (S4b-3), a fresh subagent (S4b-4), a headless run
   (S4b-5), a whole session (S4b-6). Settled by: tokens by kind per landed place for each form on the same places,
   read per request (S4b-38); and whether the place has to read while it is written.
2. **The shared start.** The parent's conversation (a fork) or a text a program made, with breakpoints (a bare
   completion). Settled by: the parent's window against the chosen text; whether variants are wanted independent
   (group 4, point 3).
3. **One model for all that share a start, or a model per place.** S4b-8 against S4b-16 and group 6, 1 (b).
   Settled by: the write weight (Q3) times the shared text times the number of models, against the strong-model
   tokens saved; Q8 per model.
4. **Keep a prefix alive by idle reads, or let it lapse and write it again.** S4b-8 and S4b-9; it sharpens the
   record's row 2. Settled by: w / r on the plan's meter; the spread of idle gaps per prefix.
5. **The five-minute life or the one-hour life for workers' prefixes.** S4b-8. Settled by: the two write weights
   (Q3); the same spread of gaps; whether the plan is inside its included usage.
6. **At a full window: compact, or end the worker and start another from the record.** S4b-14 against group 7,
   point 3, and group 8. Settled by: r x W plus the summary against S; faults after each.
7. **Revive an idle worker, or start a fresh one.** S4b-19. Settled by: the old window against S; whether the
   idle time passed T_L.
8. **Wait by event, or by clock.** S4b-25. Settled by: whether an event exists for the awaited thing; W.
9. **The centre: a model's conversation, a program inside the session, a program outside.** S4b-28, S4b-26,
   S4b-27. The record sets the first against "one program". New is inside against outside: inside has the model
   call, the clock and the meter, and runs only where mods run and inside a hook's limits; outside starts only
   whole sessions and reads state by polling. Settled by: the limits on the reference page (not read); the rate
   at which bare completions are accepted.
10. **Where a rule sits.** Words to the model, a tool list, a hook, a hook with a handler; before the action or
    after it (S4b-31, S4b-32). Settled by: a planted failure of each guard.
11. **A copy's base.** The remote default branch (one base for all) or the local head (the spanning piece
    included) (S4b-22). Settled by: where the spanning piece is landed before the round.
12. **Isolation by checked text, or no write by the worker at all.** The platform's worktree against v2's
    proposals applied by a program (S4b-22). Settled by: the share of writes that escape the four checks (a planted
    `cp`), against the cost of applying proposals.
13. **At the limit.** Wait and continue into the next window (the platform's default, S4b-7) or give up in order
    before the limit (group 5, point 6). Settled by: the owner's rule on waiting at a limit, which is in the
    repository's own instructions, and the reading error of S4b-38.
14. **A missing permission.** Wait for an answer, deny and go on, or check before the start (S4b-34; group 8,
    point 4). Settled by: the share of starts that meet one.
15. **What comes back.** A summary by the worker, a schema checked by a program, the whole stream (S4b-37).
    Settled by: faults found later per form of return; the tokens each adds to the reader's window.
16. **One piece first, or the whole width at once.** S4b-29 against group 2's closed round. Settled by: the share
    of failures that are common to workers on one start (Q9).


## S5a

## (d) New places where two mechanisms compete

| # | the place | one mechanism | the other | what would settle it |
|---|---|---|---|---|
| 1 | what stands between two steps on one place | a record after every step, so that any worker can redo or go on from it (S5a-20, S5a-22; the record's group 8) | the steps chained on one cached prefix with nothing written between (S5a-8, S5a-21) | the tokens of writing and reading the record again per step, against the chance of loss per step times the cost of starting over; Q3 |
| 2 | the slow place | found before the round by a count, cut finer and started first (S5a-10) | a second start that fires on it during the round (the record's group 2) | whether a count from the map ranks places by time (the share of the slowest caught), and the tokens of a second start against those of a finer cut |
| 3 | how what a place needs is found | a few fixed patterns made by programs (S5a-11) | the worker's own order of search, with a status and a stop rule (S5a-47) | reads of what was not given per place under the fixed patterns, against the tokens a searching worker spends per place |
| 4 | a plan changed while it runs (the record's row 3, further) | at once, by a closed list of actions, allowed only before a dependent has started (S5a-17) | only between cycles (S5a-29) | the record's measure for row 3, and the share of inserts that arrive after a dependent started |
| 5 | where a fact needed by many places sits | once in the shared prefix (S5a-13) | the needed part in each place's own text (S5a-13, S5a-2's margin) | the fact's size, the number of places, and r (Q3) |
| 6 | a batch of like items that failed alike | one repaired as the template, the repair copied to the rest (S5a-42) | each discarded and made again by itself (the record's group 3, point 4) | whether the items of one request fail for one cause (the record's row 7), and faults found later after a copied repair |
| 7 | the last step over all places | one model reports on all (S5a-40) | a program collects a record per place (S5a-3) | items missing from the report against the number of places |
| 8 | the strength of the look that makes summaries and scores | the cheaper model, as for locating and extracting | the strongest, as the field found for that step (S5a-48) | accuracy of the opening decision with summaries made by each model, on the kit's own texts |
| 9 | choosing among several that pass (the record's row 1, further) | the first to pass | grouped, measured cheaply, then dearly on request (S5a-36); or judged in pairs at M (M - 1)/2 looks (S5a-30) | the record's measure for row 1, and the looks each form spends |
| 10 | a check before the batch is sent | each layer reads the inputs again (S5a-41) | the first item is run for real before the rest (S5a-41) | faults caught per token by each |


## S5b

### (d) New places where two mechanisms compete

Each: the place; the mechanisms with where each holds; what would settle it. Nothing is decided here.

| # | the place | one mechanism | the other | what would settle it |
|---|---|---|---|---|
| 1 | what a worker is given | everything that may matter: an over-report is safe and a miss is not (S1-11; the record's section 9, question 1) | chosen for precision: a wrong inclusion costs more than a miss (S5b-25) | whether the worker can search again (a worker that loops) or cannot (one request); reads of what was not given, by kind of worker (the record's measurement 14) |
| 2 | the variants of one place | one shared prefix or setting, so that they run as one batch (S5b-26; the record's group 4, point 1) | different prefixes, so that they fail differently (the record's group 4, point 3) | how alike variants fail with and without a shared prefix (Q9), and what a second prefix weighs (Q3) |
| 3 | how attempts are spread over kinds of place | in proportion to one less the pass share (S5b-24) | by ln(1 - P)/ln(1 - q) (the record), or by the square root of frequency (9 b) | the pass share by kind, and which loss is counted: a place left failed, or tokens |
| 4 | accuracy inside the run | a needed accuracy per place before it lands (the record's group 3; S5b-21) | a steady low error rate with a clean-up at the end (S5b-34) | whether a fault landed in one place makes other workers fail or pile onto it, and whose tree the run works in |
| 5 | the claim on a task | a lock by file (S5b-35: it served 16 with whole tasks; S5b-38: the platform's task list) | no shared claim: tasks handed out from above (S5b-34: locks failed at 20), or a dispatcher that is a program (the record's group 5) | how long a claim is held against how often the shared file is touched; with a program handing out, the question does not arise |
| 6 | reachability | stored for every pair (S5b-14, the 2015 form) | computed at the question (the 2020 form; S1-13) | rows per node on the repository's own map; questions asked per edge changed |
| 7 | after a failure with the same inputs | no second run: the key or the intermediate state is already known (S5b-13, S5b-27) | a second try from a fresh start (the record's group 3, point 4) | how often a second try on equal inputs passes where the first failed (Q8 counted by tries) |
| 8 | how the variants of a hard place are chosen | one after another, each from all results so far (S5b-30; S2-17) | M at once (the record's group 4, point 2), or rounds between the two (S5b-26 took a batch first and a sequence after) | the time of one write and check (Q13) against what a later variant gains from an earlier failure |
| 9 | waiting on a batch | the next step when all of this step have finished (S5b-16, S5b-36) | the next task as each one finishes (S2-8; the record's group 1, point 3) | the spread of times within a batch (the record's measurement 12) |
| 10 | a decision several pieces lean on | every worker sees every other's whole trace (S5b-37) | a recorded decision that pieces point at through a checked reference (S5b-34), or the neighbour's side as fixed text written first (the record's group 1) | tokens per worker for each; whether a program can check such a reference in the repository's language |
| 11 | the tier for a kind of place | the cheaper tier with several variants and a selector (S5b-22) | the dearer tier once, where its fold is above its price ratio (S5b-31) | the pass share by tier and kind (Q8), the weights (Q3), and whether the place has a check that runs |
| 12 | how landed changes are checked together | a sweep that groups changes whose reaches overlap (S5b-8) | the record's competition 6: batches, pairs, or any order | the share of faults that belong to two places; the cost of the ordering pass |
| 13 | order among ready work | the oldest first (S5b-29) | by worth, by lap, or the slow ones first (S2-24; the record's group 2; S5a's C11) | the spread of times by kind of place |


## S6a

## (d) New places where two mechanisms compete

| # | the place | one mechanism | the other | what would settle it |
|---|---|---|---|---|
| 1 | how many failures before a place is discarded | one or two tries, then discard (S6a-22; the record's group 3, point 4) | a counted mark: four or more before destruction, each removable (S6a-36) | the share of failure marks that are false (a check that fails a right place), and the cost of a remake |
| 2 | what is done with a stuck place | discard and make again (S6a-22) | undo part of it by force and release it for another chance (S6a-34); or hand it to a second tier (S6a-32) | whether an attempt after a partial undoing passes more often per token than a fresh one, and the share of places the first tier leaves |
| 3 | when a second start fires | at a fixed lap (the record's group 2, point 4) | at a constant chance per unit of time while armed; and a place's spares held once its first start has fired (S6a-2) | the spread of times per kind of place |
| 4 | where the reserve goes when work slows | to places already in work, with areas not started held back (S6a-2) | spread over all armed places alike | whether the slow places are those in work or those ahead; joins the record's section 5, row 8 |
| 5 | which passing variants go on | the first that passes ends the place (the record) | a fixed share goes round again whatever its quality (S6a-18); or descendants in proportion to a graded score (S6a-19) | whether faults found later fall with the rounds a place went through, and whether its check can be graded |
| 6 | where the pressure of selection comes from | a limit on tries (S6a-22) or a scarce judge with a deadline (S6a-23) | scarce check slots, a budget that runs down, landed results that harden the test (S6a-24) | in the field's model the second set is weak or late; for code, the quality of early against late output under each |
| 7 | how looks and picks are handed out | at random, with spares (S6a-12, S6a-14) | by a list (the record's group 1, point 4) | nothing to measure where a program can list; the law gives the price of the first (about 2.6 times at the sizes worked) |
| 8 | where the spend on accuracy goes | more looks in a row (S6a-28: a floor reached only slowly; every look costs every item) | a look that misses less (S6a-29: a wider plateau) or tells by speed (S6a-30) | the miss share per kind of look against its tokens (Q10) |
| 9 | what ends a phase | the holder's own clock (S6a-26) | a gate that waits for every condition (S6a-6, S6a-7) | whether an unfinished item can be told from a finished one cheaply at the clock's end; the spread of times |
| 10 | how a stop is kept alive | a hold that rests closed and is lifted by a report (S6a-9) | a check that is called, and proof-tested with planted faults (the record's group 3, point 6) | the cost of a report per passage against the cost and rate of proof tests |
| 11 | when costly growth starts | on excess starts as the routine (the record's group 4) | only when independent signals agree (S6a-27) | the chance of a false start against the cost of the growth it sets off |


## S6b

### (d) New places where two mechanisms compete

| # | the place | one mechanism | the other | what would settle it |
|---|---|---|---|---|
| 1 | how finely a pass is cut | many fresh stages (S6b-9) | few longer runs, each driven to its best time (S6b-12); fewer starts (S6b-37) | the order of the kit's work (the record's measurement 11), what a start weighs (Q3), faults by position in a worker's life |
| 2 | the load in one request | held low, one item fed at a time (S6b-10, faults of higher order) | a collection of places per request (`TRANSFER.md` section 5, row 7) | the two exponents; whether like items in one request spoil each other |
| 3 | conversion per pass | low, for the pool's throughput (S6b-11) | high, to spare a check that saturates (S6b-15) | the check's time and slots against a worker's |
| 4 | when one worker stalls | the others keep their own load and throughput falls (S6b-8) | the total is kept and the others take more (a fixed-rate dispatcher) | where the rate is set (S6b-21); the fall of q with load |
| 5 | the form of the controller | single rules with selectors (S6b-23, S6b-24) | one program deciding all settings together | how many limits move within a job; what a joint failure costs |
| 6 | how a slow true measure acts | through the set point of a fast proxy (S6b-25) | directly on the setting | how closely the proxy follows the measure (Q8, Q10); the ratio of their times |
| 7 | the count of looks | one e0 and one m (the record) | a sum by kind of cause (S6b-28) | miss shares by kind of fault (Q10 by kind) |
| 8 | a second look | the same look again, voted (S6b-31, chance misses) | another kind of look (S6b-31, blind spots) | the same place looked at twice by one model and once by another: which misses repeat |
| 9 | sizing looks over a job | a coarse score for all, the sum for the few (S6b-35) | the sum for every place | the number of places and the spread of the coarse score |
| 10 | which tier does a place | a cascade per job (S6b-1 to S6b-4) | a route fixed by kind of job (CLAUDE.md rule 5) | whether tiers have separate supplies (Q3); q per tier and kind |
| 11 | a worn worker | renewed in place by a grade (S6b-44) | every request fresh (S6b-42) | the worth of a worker against the fill of its window; the start's cost |
| 12 | the first results of a round | an early check before the width is spent (S6b-39) | the whole width at once (group 1) | the delay of the check against the cost of a wrong round |
| 13 | what is fixed in the redo loop | a flow inside the loop (S6b-22) | the fresh feed | whether a job has a rate it has to keep |
| 14 | where a job's plan comes from | a released description per kind of job (S6b-41) | a plan made by a model for each job | how alike jobs of a kind are |


## S7

## (d) New places where two mechanisms compete

| # | the place | one mechanism | the other | what would settle it |
|---|---|---|---|---|
| 1 | a place's view | one prefix shared by the places of an area (S7-6) | a view made for each place by its own rule (S7-4) | n against w(1 + x)/(1 - r(1 + x)): the places per prefix, the extra length x, and Q3 |
| 2 | variants and looks | every variant over one cached prefix (group 6, point 1 (a)) | each over a cut drawn anew (S7-16) | the share of misses that belongs to the cut, and w |
| 3 | where accuracy is bought | more opening (error as cost^(-1.4), S7-9) or thicker summaries | repeated attempts (cost^(-1/2), S7-16; groups 3 and 4) | the kit's own two curves (list e, 6 and 7) |
| 4 | the size of an area | larger, since every overhead falls with grain (S7-15) | more and smaller pieces, for balance and small writes (groups 1 and 7) | copied tokens per place against items per area, from transcripts |
| 5 | items that span | a region of their own, done first (group 1) | copies in every region they touch, or regions that overlap (S7-28) | the share of items with edges into several areas; how often such an item changes |
| 6 | summaries after a landing | made again at once, or on need by a bit (S7-11) | held as a delta and merged every k landings (S7-19) | k* = sqrt(2 w P/(r d)); whether a model reads the summary at all |
| 7 | a law the work must keep | kept by construction (mutual pairs, S7-10) | left free, so that its breach measures the error (S7-17, e) | whether anything else measures that error |
| 8 | which prefixes stay loaded | the one with the farthest next queued use, where the queue is known (S7-21) | estimates from the past (S7-21, S7-22), or a share by frequency (the record's 9 (b)) | how much of the round's uses the ledger knows ahead |
| 9 | the opening rule | on fixed attributes, applied before the round, no false positives (S7-2, S7-14) | by estimated error against the place's need (S7-4) | whether a scale exists before the round, and the tail of misses under the fixed rule |
| 10 | the check | one check on the whole job | the distribution over places, with its outliers (S7-17, b) | whether single large faults pass the whole check: planted faults |
| 11 | the shape of shared text | levels, each inherited by all below (S7-10) | one list per area without levels (S7-6) | places in work per area per round, and whether the upper levels stay the same text (Q4, Q5) |
| 12 | dealing places to slots | blocks by estimated work, corrected by 0.75 of the last imbalance (S7-14) | places pulled by free slots (group 5, point 3); a cut by fixed borders (group 1) | how well a place's last cost foretells its next |


## S8a

## (d) New places where two mechanisms compete

| # | the place | one mechanism | the other | what would settle it |
|---|---|---|---|---|
| 1 | what a place shares its prefix with | its neighbours along the code (S8a-19, S8a-20) | its kind, wherever it lies (S8a-22) | the read table after balancing (S8a-24): the share of a place's needs explained by distance and the share explained by kind; and Q4, since one chain of prefix lets only one be the outer |
| 2 | who sets an area's rate | a dispatcher that pulls starts by the bottleneck's free capacity (the record's group 5, point 3) | each area draws by its own need against one head held at the root (S8a-9); or capacities that grow and shrink by a local rule (S8a-12) | whether the meter binds (then local draws take from each other: S8a-7); and how many sensitivities the local rule needs set (seven in the field's model) against the loss from constant set points |
| 3 | what becomes of the loser of two parallel paths or attempts | stopped and dropped (v2); kept as a spare (the record's group 4, point 6); discarded and made again (group 3, point 4) | its material moved into the one that stays (S8a-15) | whether what the loser holds is usable by the winner without undoing the independence that later looks and spares need (Q9) |
| 4 | where the excess is put | in starts a program prepares from the map (the record's group 2) | in paths started at random where need passes a threshold, then tested for redundancy (S8a-14) | the share of a job's places that the map cannot name before the round (v2's test step 3) |
| 5 | the shape of the tree of work | every leaf under one root (the record's group 5, point 1, for the hand-out) | a branching of areas; or one trunk passing each leaf (S8a-5); the record's group 6 has a branching for the text | how a unit's cost rises with the leaves below it and how the cost per leaf of shared text falls: the two exponents of S8a-4, measured |
| 6 | how a worker's view is put together | by opening the nodes of a tree of summaries by a rule of error (the record's 9 (a); S7) or by likeness (9 (c)) | by a walk from the place along the structure, with stops (S8a-20) | misses per token of view, each way, on the same places |
| 7 | where the borders of pieces fall | at arbitrary places, the whole covered without gaps (the record's group 1; S8a-21's moving state) | at marked stops, with passing walks (S8a-19, S8a-21's reading state) | what the piece is for: the field uses the first only where nothing reads the thread; reads across each kind of border, from the table |
| 8 | growth of what is used most | winners expanded (the record's group 4) | the same rule tips into one path under a fixed total unless need is signalled (S8a-12, S8a-13) | one run under a binding meter with two parallel areas, with and without the signal of need |
| 9 | where the sharing valve sits | at the bottleneck (the record's group 5, point 3) | one tier above the leaves, at the level that holds most of a place's waiting (S8a-8) | a place's waiting time by level, measured |


## S8b

## (d) New places where two mechanisms compete

| # | the place | the mechanisms | what would settle it |
|---|---|---|---|
| 1 | how an item of a large store is addressed | a place-value tree (S8b-8: order visible, a wrong step high up is not corrected); independent parts of like size (S8b-1, S8b-10: correction, no order, a table as long as the range to read it back, S8b-3); a tag that keeps likeness (S8b-11) | what the reader needs (the exact item, the nearest item, or the item in spite of a wrong cue) and the measured share of wrong first steps on a way down |
| 2 | the fan-out of the tree of summaries | the code's own fan-outs; about three, with levels a program adds (S8b-8) | the fixed cost of a level (a request or none), and the share of ways down that open the wrong child at each fan-out |
| 3 | the key of a stored item | exact equality (the record's group 6, point 6); a separating key of a set degree (S8b-13); a threshold of likeness (S8b-16) | the share of a job's places that are near-equal and not equal, and wrong reuses against missed reuses at each setting |
| 4 | upkeep of the map and its summaries | update by increments (the record's 9 (a)); rebuild from the code at an interval the drift law gives (S8b-4) | the fault per increment of each updater, and what a rebuild costs (nothing in tokens for a program's state; its tokens again for a model's) |
| 5 | what is gone over in idle time | priority by counted use (S8b-21); a mark set by result or by word (S8b-22); shares by frequency of need (S8b-32); the surprise signal (S8b-29) | which of the four predicts that a later job uses the entry |
| 6 | how a remembered entry grows | a fixed step with a discount (S8b-33); a constant factor with a cap; separate exact entries that never merge | the share of kinds that recur, and the faults traced to an old entry applied to changed code |
| 7 | who acts for a kind of place | a planning request; a stored rule applied by a program (S8b-27) | both scored on the same cases per kind; the count of cases at which they cross |
| 8 | the law of several looks | independent chances to reject, m to the power n (the record's group 3); overlapping pulls on one pool, 1/(1 + B) (S8b-31) | the joint table of what the looks miss (Q9, Q10) |
| 9 | whether a look is applied | the count of looks the job's size asks for (the record's group 3); harm against catch at one price (S8b-39) | the share of sound places each look refuses or spoils, and the price |
| 10 | a failed attempt (adds to the record's section 5, row 4) | one bounded edit at one test, then drop (S8b-37); few tries, then discard; rounds of near variants on copies (S8b-38) | faults found later by the path the kept attempt took |
| 11 | which passing attempt is kept (adds to row 1) | the first to pass, which is the first to be ready (S8b-35); one chosen by a scarce second look at another feature (S8b-34) | as row 1 says, and whether first-passing attempts are the shorter ones |
| 12 | where a finding is written | at once into the standing store when it fits a frame (S8b-23); into the job's record until like cases have come (S8b-20) | a measure of fit and the share of wrong filings; how long the fast copy has to be kept (S8b-28) |


