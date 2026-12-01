# The kit's architecture: shared decisions first, then many writers, a checker behind each (hypothesis, 2 December 2026)

Written by the design session of the kit's research and architecture round (session c65465d5, Fable; top session
470516f5). Briefs: `research-tree/build/briefs/KIT-ARCH-DESIGN.md` (its last section governs) and
`KIT-ARCH-COMMON.md`. The owner's words in `research-tree/build/KIT-SPEED-STATE.md` outrank everything here.
Working notes, with the chart of everything the five fields offer and the comparison of the candidates:
`docs/program/hypotheses/KIT-ARCHITECTURE-2026-12-02.notes.md`, part two (sections 4 to 12).
Diagram for the owner: `docs/program/hypotheses/kit-architecture/kit-pipeline.drawio`, picture beside it.
The earlier hypothesis (`KIT-SPEED-HYPOTHESIS-2026-12-01.md`, D60 to D77) stays as the record; decisions here are
numbered from D80.

Not reached by a graph of thoughts: one designing session worked by the method the three learning sessions fixed from teaching material (notes file, section 3): the problem framed and the job modelled from counts before any field file; all five field files read whole and every offer charted by its mechanism; five candidate architectures on one sheet; criteria before scores; the candidates set against the evidence and ranked by what speaks against each; the carrying passages re-opened at their sources; a review of the choice as a system; an attack on it. No separate runs generated or scored thoughts.

**Standing of everything below.** Nothing is built. Nothing was run, simulated or trained in this round. Every figure
is a count of the owner's past transcripts (564 writing jobs, 327 hours, one person, one machine) or a calculation
from such counts, and is called so. Nothing is tested. Fast output is out of every figure. This is not passed: a
pass is the owner's words in the journal.

## 0. The answer first

- **The architecture.** A pipeline of eight parts. A program keeps a map of the code. A gate decides from size
  whether a job stays in one session. One planner writes down the decisions that more than one piece of the job
  shares, as exact joins, and gives a place away as soon as its borders are fixed. Many writers then work at once,
  each warm over a run of nearby places in its own copy of the code. A program checks every write where it is made
  and sends failures back to the writer that made them. Passed pieces are joined in batches through one check of
  the whole. A program, not a model's turn, decides what starts next. Commands run beside the work in every session.
- **Why this one.** Five architectures of different kinds were set side by side. Four fall on counted facts: the
  present design on limits its own shape makes; one writer alone because three quarters of the hours are in jobs it
  cannot speed; a race of whole attempts because sessions of one model fail alike; hand-out without fixed decisions
  because writers side by side clash on decisions nobody wrote down. The chosen one is capped by what the problem
  itself needs in order (the shared decisions, the longest chain of true dependence, one check of the whole), and
  its two weak spots are covered by two of the others, used as parts.
- **Expected gain.** By calculation on the same counts and in the earlier rounds' own arithmetic, the cap moves
  from 3.08 times stock (the present architecture's ceiling, weighted by time) to between 3.6 and 4.8, most on the
  jobs that hold the hours. Three effects outside that arithmetic push further. These are estimates.
- **The three weakest points.** How fast a writer starts when it is handed its part of the joins (not counted; the
  whole grain of the design hangs on it). How long the first, serial step is and how often it is wrong. That every
  figure comes from one person's history and that nothing has run.
- **Measured first when testing starts.** A writer's time to its first write when handed joins and exact places,
  against a fresh helper. The first step's length against the stock front, and how often joins change after work
  began. How many places a planner can name per job.

## 1. What limits a job: the problem's own limits, and the limits a design makes

Started from the job as work with dependencies, not from the earlier model (a front, equal pieces one per file, a
check). Full model with its counts: notes, section 5.

**The problem's own limits.** They hold for any architecture.
1. True dependence. Some work needs another work's result: a shared decision before its users, a thing before its
   test. With unlimited sessions a job takes the longest chain of such dependence.
2. Discovery. The parts of a job are not given. Finding some of them needs the result of earlier parts.
3. The token rate. A chain of dependent writing cannot come out faster than one session writes.
4. Commands take their own time. The longest dependent chain of them is on the path; their sum is not.
5. Acceptance. The parts must meet at least once, in one check of the whole.
6. The person's turns. 7. The platform: sessions at once, the plan's token windows.

**Limits a design makes.** Each is somebody's choice, and each is in stock Claude Code or in the present design.
- One thread for everything. Stock is a line with no room between its stages, so every stop anywhere stops all of
  it: 15.8 % of a job's work time is a thread waiting on one command with nothing else going on (count 15).
- A lead that works alone before anything is handed out: the front is 12 % of the work and 38 % of the present
  design's limit (ceiling table).
- A piece equal to a file and not divisible: the largest piece is 2.1 times the mean and holds 21 % of the work
  after the front (count 15).
- A group awaited as a whole: the lead's next message comes a median 83 s after a helper returns, 3.9 s of it the
  lead's own model time (count 15).
- Helpers that start from nothing: a median 208 s, 13 turns and 17 calls to a first write, then typically one file;
  a thread already at work reaches its next new file in 44 to 60 s (count 13).
- One check at the end: 9.6 % of pieces were redone (count 2, a proxy), so a job of n pieces is clean with a chance
  of about e^(-0.096 n) (calculation).
- Facts about the code's structure gathered by model turns that a program can supply.

## 2. Five candidate architectures, side by side

Each is a class with parameters. The full sheet and the matrix of candidates against evidence: notes, sections 8, 9.

| | I. Lead and helpers (the present design) | II. One warm line | III. Shared decisions first, then many writers | IV. Race of whole attempts | V. Streamed hand-out, no fixed decisions |
|---|---|---|---|---|---|
| what it is | a lead's front, then file-sized pieces to fresh helpers, one check | one session writes; commands, look-ups and repeated edits are taken off its path | a map, a planner that fixes the joins, writers at many places, a sorter behind each, landing in batches | k sessions each do the whole job; a selector keeps one | a planner names pieces as it reads; a program hands them out; conflicts are repaired afterwards |
| must know, and when | the split, by the lead's turns | nothing ahead | the code's structure before the job; the joins early | the selector, before | nothing ahead |
| largest part that runs alone | the front, then the largest file-piece | the whole job | the shared decisions, then the longest run of dependent places | the whole job | the planner's stream |
| what caps the whole | front + largest piece + check + a start per helper | one session's writing rate on the whole job | shared decisions + longest true chain + one check + the platform, plus the writer's start | the fastest of k alike attempts | clashes of unwritten decisions |
| is the cap the problem's | no | no | yes, but for the writer's start | no | no |
| weak at | the front; errors found late; the wait for the slowest | jobs with many independent parts | small jobs; targets found while working; a wrong first step | failing alike | writers deciding one thing two ways |
| covered by | nothing inside it | nothing inside it | II below the gate; V's growth through the planner; dear checks on the first step | nothing | nothing but III's first step |

Why each fell, by the evidence against it (the items that fit every candidate tell nothing and are left out):
- **I** falls on six counted items, each a limit its own shape makes: the helper's start, the wait at the join, the
  redo found late, the unwritten shared decisions, the largest piece, the serial front.
- **II** falls as the whole on one item: jobs over 40 minutes hold 76 % of the hours and its ceiling from counts is
  about 1.4 pooled (calculation: 15.8 % waiting on commands and 11.1 % look-ups removed entirely). It stays as the
  line every session runs and as the whole pipeline for a small job.
- **IV** falls on two: copies of one design fail alike, and the spread between alike pieces of work is small (count
  11: p10 0.82 of the median), so the fastest of several is about 1.2 times one at most (calculation).
- **V** falls as a whole on the builders' own failures (two builders report writers deciding one thing two ways) and
  on late redo. Its hand-out by a program on each result stays as III's dispatcher.
- **III** has two items against it, small jobs and targets found while working, and each is covered by another
  candidate used as a part.

## 3. The chosen pipeline

For each part: what it does, what it must know and when, what it is weak at, which part covers that, and what
breaks without it. Eight parts.

| part | does | must know, and when | weak at | covered by | without it |
|---|---|---|---|---|---|
| 1. Code map (a program, before the job) | keeps what is defined where, who uses it, which tests touch it; no build needed | the repository only | code whose links are made at run time; it over-reports on purpose | the planner prunes; the checks catch a miss | planner and writers find structure by model turns; places cannot be listed |
| 2. Size gate (first turn; again after the joins) | keeps a small job in one session | places and groups from the map; later the pieces | a first estimate can be wrong | the dispatcher can widen a job later | small jobs are made slower |
| 3. Planner (one session) | writes the joins: the places, what each must do, the exact form of every seam, the check each piece must pass; gives a place away when its borders are fixed | the request; the map's candidates | it is serial; a wrong join is inherited by every piece | a program's check of the seams and one fresh reader, before work spreads; a changed join cancels its places at once | writers decide shared things two ways; nothing can start early |
| 4. Dispatcher (a program) | starts the next writer, keeps claims and done-state from observed facts, wakes on each event, watches for loops and stalls | ready places, free slots, check results | it cannot judge content | the planner decides content | the join waits on a model turn; workers idle |
| 5. Writers (many sessions, own copies) | each takes a run of nearby places; an idle one takes a slow run's unstarted places; a repeated edit is written once and applied by script | its part of the joins and exact locations | a window fills; writers of one model err alike | runs of bounded length; checks of another kind | one fresh helper per file, as today |
| 6. Sorter (a program, at every write) | runs the cheap checks in rising cost; sends a failure back to the same writer with the failing place; lets a piece leave the loop after a computed number of passes | the checks: syntax, build or types, the place's tests, the seam's check | wrong work that passes weak checks | the whole check; a fresh reader at the end | errors are found at the end, with the rest of the job built on them |
| 7. Landing line (a program, one check slot) | takes all passed pieces that wait as one batch, joins them, runs the whole check on exactly the result, splits a failed batch to name its piece; its backlog slows new starts | which change belongs to which piece | a fault that belongs to two pieces | splitting the batch | one join of everything at the end, awaited as a group |
| 8. Command runner (in every session) | long commands run beside the work; a blocked writer goes on past the block with a marker | nothing | nothing ready to fill the wait | the dispatcher's next place | a session waits on its own command |

The hand-back states what is done and what is not from the program's facts; a marker left in the code fails it; one
fresh reader that wrote nothing reads the joined change against the request.

**As a system (stocks, flows, loops).** Work waits in one place by design: passed pieces in front of the landing
check. Work in progress is at most one place per writer. Nothing waits between a write and its sorter. Four loops,
nested by speed: write, sort, fix (seconds, inside one writer); landing check, the piece at fault, back to its
writer (minutes); a join changes and its places are re-opened (the dear one); the landing backlog slows new starts
(the pace). When writing is relieved the pile moves to the landing check, which is why it takes batches; then to
the planner's naming of places, which is why the map exists; then to the platform's session limit and the plan's
token windows, which are not the kit's to relieve. Every size (run length, writers at once, the backlog allowed,
passes before a piece leaves the loop) is computed from rates measured on the job, never set by hand.

## 4. The graph of decisions

Dependency order: D80 (what a job is) → D81 (the kind of architecture) → D82 (the map) and D83 (the gate) → D84
(the shared decisions) → D85 (writers) and D86 (a writer's start) → D87 (the sorter) → D88 (landing) → D89 (the
run-time decisions). D90 (commands) hangs on D81 alone. D91 (no trained part) hangs on D82 and D89.
In "Rests on": "count first" names a count or measurement that has to be made before the decision stands;
"assumption" has its reasoning under "Why". Rules P and A are those of the notes file, section 2; "re-opened" marks
a passage this session read at its source.

### D80. What a job is: work ordered by true dependence only

**Depends on.** The owner's demand that a ceiling be the problem's own; section 1; the state file's list of
assumptions that are not facts (item 1).

**Alternatives.** (a) A front, then equal pieces one per written file, then a check (the earlier rounds). (b) Work
in which only "this piece needs what that piece writes" orders two pieces, found partly while working. (c) A plan
of all pieces and their order, fixed before the work.

**Ruled out.** (a) by count 15: the largest piece is 2.1 times the mean and 78.6 % of files are written once, so a
file is not the grain of the work; the state file names it as the earlier designer's own model, and the 3.08
ceiling belongs to it. (c) by the systems in real use that the code-structure field read: dependencies found while
working are their normal case, and they run without a full plan.

**Choice.** (b).

**Why.** No schedule beats the larger of work over workers and the longest chain, and the chain belongs to how the
work is cut, not to the job. Two pieces that write one file without reading each other are not ordered: each gets
its own copy and the copies are merged (the compiler course's removal of false dependence, re-opened). Waiting is
reasoned about as a line of stages: with no room between stages every stop adds, and room wins the loss back (P24,
re-opened).

**Rests on.** record: `research-tree/build/units/kit-speed/MEASUREMENTS.md`; record:
`research-tree/build/units/kit-speed/arch/LANE-C.md`; record:
`docs/program/hypotheses/KIT-ARCHITECTURE-2026-12-02.notes.md`; D 4.2 (data can refute an independence, never prove
it: so order is taken from declared sets and a check, not from history); count first: the longest chain of true
dependence in past many-file jobs, which no round has counted.

**Refuted if.** That count shows a chain above about half of the work in most many-file jobs. Then jobs are serial
by nature and no arrangement of sessions gives more than twice.

### D81. The kind of architecture: shared decisions first and many writers, with the one-session line inside it

**Depends on.** D80; section 2; the criteria fixed before the candidates were scored (notes, section 9).

**Alternatives.** The five of section 2, and pipelines made of several.

**Ruled out.** I as a whole by counts 13, 15 and 2 (the start, the join, the largest piece, the front, late redo).
II as the whole by the ceiling table: 76 % of hours are in jobs over 40 minutes, beyond its reach. IV by P45 and
P61 (re-opened: "simply running three copies of the same buggy program is likely to produce three identical
incorrect results"; the correlation between members "limits the benefits of averaging") and by count 11. V by the
builders' accounts in the agent-systems field (re-opened) and by count 2.

**Choice.** III as the spine; II inside every session and as the whole pipeline below the gate; V's hand-out by a
program as III's dispatcher; IV at one inherited step only, and only on a count (D84).

**Why.** III is the one candidate whose cap is made of the problem's own limits. Its two weaknesses are another
candidate's strengths, which is the owner's principle of parts that cover each other. An architecture is chosen
function by function, and most good ones are mixed (P72). Fixing the interfaces first is what lets parts be made
"almost independently and in parallel" and tested alone, with the last test "a checking activity" (P71, re-opened).

**Rests on.** record: `research-tree/build/units/kit-speed/start/ceiling.txt`; record:
`research-tree/build/units/kit-speed/arch/LANE-B.md`; record:
`docs/program/hypotheses/KIT-ARCHITECTURE-2026-12-02.notes.md`; D 1.2 (all of the data is still one person's
sample); assumption: his jobs stand for the jobs a kit will meet.

**Refuted if.** In paired real runs on jobs over 40 minutes the pipeline is not faster than the present design
would be at its own ceiling on the same jobs.

### D82. The code's structure comes from a program, before the job

**Depends on.** D80, D81.

**Alternatives.** (a) The model finds structure by its own turns (stock). (b) A map from syntax alone, per file, with
no build: what is defined where, who refers to it, imports, which tests touch a file; kept between jobs and updated
per change. (c) A full index that needs the build. (d) A trained predictor of the files a request will touch.

**Ruled out.** (a) as the only source: the lead has no view of the whole repository at its start, and look-ups are
11 % of a job (count 14). (c) as the base: it fails where the build is broken or the language is dynamic; it is a
later layer where the build exists. (d) by the owner's own record (every learned form within about 0.015 of
counting; about one right file in seven of the top ten) and N 8.4.

**Choice.** (b), built to over-report. It gives the planner its candidate places, each writer its locations, the
sorter the tests of a place, and the landing line the answer whether a change moved a signature.

**Why.** What does not depend on the request is computed before the request (P37). A cheap broad stage is judged for
not losing the right items, the dear stage behind it for choosing (P35). A structure estimate is safe when it
over-reports and useless when it misses.

**Rests on.** record: `research-tree/build/units/kit-speed/arch/LANE-C.md`; record:
`docs/program/hypotheses/KIT-ARCHITECTURE-2026-12-02.notes.md`; N 8.4; count first: on each codebase, the share of
a job's final places that the map's candidates held, and the map's build time.

**Refuted if.** With the map in hand the planner's and writers' look-up turns do not fall, or the map costs more
time per job than the look-ups it replaces.

### D83. The size gate: decided first, from size alone, at two fixed points

**Depends on.** D81, D82.

**Alternatives.** (a) No gate. (b) A gate on every step, to the second (the earlier rounds). (c) Two looks, cheapest
first: after the map's answer (places, independent groups) and after the joins (pieces, longest chain), each an
upper limit on the gain, work over (serial part so far + largest piece + check); one session when the limit does
not clear a writer's start. (d) The model's judgment.

**Ruled out.** (a) by count 15: one-file jobs are 34 % of jobs, and in jobs under 7 minutes the front is half the
work. (b) by the state file's assumption 6: its strictness was the designer's choice and its gates cost speed in
the estimates. (d) by count 15: a helper ran before the lead's first write in 10.5 % of jobs.

**Choice.** (c). A job kept in one session is widened later by the dispatcher's own rule if it grows.

**Why.** The process-design field decides level by level, coarse first, and keeps small production in one vessel.
Its rule that the estimate only falls does not carry whole, since finding more places can raise the limit; hence
the second look and the later widening.

**Rests on.** record: `research-tree/build/units/kit-speed/arch/LANE-F.md`; record:
`research-tree/build/units/kit-speed/MEASUREMENTS.md`; count first: whether places and groups in the first turn
predict a job's size class.

**Refuted if.** In real runs the share of jobs slower than stock is larger than the share by which two stock runs
of the same job differ from each other.

### D84. The shared decisions: written first, as joins, by one planner; a place is given away when its borders are fixed

**Depends on.** D80 to D83.

**Alternatives.** (a) None written: pieces cut by file, decisions made inside each writer's actions. (b) A complete
plan of all pieces before any work. (c) The joins only: the places, what each must do, the exact form of every
seam between pieces (a signature, a schema, a test), the check each piece must pass; details of the pieces left
open; a place handed out as soon as its borders are fixed while the planner goes on. (d) Several planners write
whole candidate sets of joins and a selector made beforehand keeps one.

**Ruled out.** (a) by the builders' accounts (re-opened: "actions carry implicit decisions"). (b) by the ceiling
table: a planning phase that must finish first stays on the path (the front is 38 % of the present limit). (d) as
the default by P45 and P61, and because the slowest of several plus a selection is longer than one attempt unless
one attempt is often wrong, which is not counted.

**Choice.** (c). Because every piece inherits the joins, they get two checks of other kinds before work spreads: a
program builds the seams as stubs against every place that uses them and runs the existing tests; one fresh
session that did not write them reads them against the request. Work on a place whose join changes is cancelled at
once, not finished. A join that changes an existing interface is staged as add the new, move the users, remove the
old. A place a writer finds enters through the planner. (d) is switched on by a rule, not by taste: when the share
of jobs whose joins changed after work began, times the redo that caused, exceeds the selection time plus the wait
for the slowest candidate.

**Why.** Four fields that did not read each other say the same: the cell copies at many origins only from a
template; a synthesis is planned as its set of joins; code parts depend on summaries, not bodies; builders of agent
systems fixed their clashes by one owner per decision. This is the one step that is serial by nature, so the design
shortens it (the map, finders beside it) and does not pretend to divide it.

**Rests on.** record: `research-tree/build/units/kit-speed/arch/LANE-E.md`; record:
`research-tree/build/units/kit-speed/arch/LANE-F.md`; record: `research-tree/build/units/kit-speed/arch/LANE-C.md`;
record: `research-tree/build/units/kit-speed/arch/LANE-B.md`; D 4.3 and D 4.8 as an analogy only (a split rejoins
without noise only when what the parts share determines one side); count first: the step's length against the
stock front on many-piece jobs, and the share of jobs whose joins changed after work began; assumption: for a job
whose shape is fixed early, its shared decisions can be written early.

**Refuted if.** The step is as long as the stock front on many-piece jobs, or re-opened places after changed joins
cost more than the early start gained.

### D85. Writers: warm sessions on own copies, each a run of nearby places; claims kept by a program

**Depends on.** D82, D84.

**Alternatives.** (a) One fresh helper per file. (b) One fresh session per place. (c) A session takes a run of
places near each other in its own copy of the code; a program keeps claims and done-state from observed writes; an
idle writer takes unstarted places from the longest remaining run, never a place in work; results are kept as they
land. (d) Several writers in one checkout with locks they keep themselves. (e) For the same edit at many places:
one writer writes the operation, a program applies it everywhere, and places where it fails go back to a writer.

**Ruled out.** (a) and (b) by count 13 (208 s against 44 to 60 s; one file per helper) and count 15 (the median
piece is 43 s, below what a new session costs). (d) by the builders' accounts (agents holding locks: twenty ran at
the pace of two or three), by count 1 (a writing shell command in 92 % of pairs: writes a program cannot see), and
because the chemistry field has no two hands on one object.

**Choice.** (c), and (e) wherever the joins say one change at many places.

**Why.** Both natural-science fields keep the worker on its stretch: the cell's copying machine is held on its
track and reused for the next fragment; a synthesis runs dependent steps without a hand-over. The counts here say
the same without any analogy. Open borders remove the wait for the largest piece: no partition is planned, and what
a slow writer has not started is taken by others. Own copies remove every order that is not true dependence. A
run's length is bounded because a window fills and its turns slow.

**Rests on.** record: `research-tree/build/units/kit-speed/MEASUREMENTS.md`; record:
`research-tree/build/units/kit-speed/arch/LANE-E.md`; record: `research-tree/build/units/kit-speed/arch/LANE-F.md`;
record: `research-tree/build/units/kit-speed/arch/LANE-A.md`; D 4.2; count first: time per place along a warm run,
and where it starts to rise; count first: the share of a job's places that are one edit repeated; count first: how
many places a planner names per job against its files.

**Refuted if.** Time per place in a run is not clearly below a fresh session's on the same places; or a planner
names no more places than files; or own copies fail to join so often that most batches are split.

### D86. A writer's start: its part of the joins and exact locations are handed in

**Depends on.** D82, D84, D85.

**Alternatives.** (a) A short brief; the writer finds its way. (b) A fork of the planner's window. (c) Its part of
the joins plus locations (files, lines, symbols) from the map; never a summary of code. (d) Writers kept warm
between jobs.

**Ruled out.** (a) by count 13. (b) as the main means by the one real measurement of this track (a fork reached its
first write a median 19 s later than a fresh start, one start per arm) and count 6 (a fork starts at the lead's
window, a median 158 K). (d) because the texts on workers that keep state were never fetched: nothing is rested on
it.

**Choice.** (c).

**Why.** In the counts a helper's start grows with its calls before the first write: 26 s with 1 to 3 calls, 104 s
with 4 to 8, 395 s with over 20 (count 13). One builder reports 4 to 8 model calls for a piece handed over fully
scoped (re-opened). Builders hand in locations, not prose, because a summary can mislead.

**Rests on.** record: `research-tree/build/units/kit-speed/MEASUREMENTS.md`; record:
`research-tree/build/units/kit-speed/arch/LANE-B.md`; count first: a writer's time to its first write when handed
(c), against a fresh helper on the same piece; assumption: the calls before a first write are mostly locating, not
deciding (not counted).

**Refuted if.** With (c) a writer's start stays above the time of the run it is given. Then a new writer never pays
on a median job, pieces finer than a file are not worth handing out, and the design falls back to the grain of I.

### D87. A sorter behind every writer: a program, at the write; back to the same writer; a computed way out

**Depends on.** D84, D85.

**Alternatives.** (a) One check at the end. (b) A full test run as a gate on every piece. (c) At every write a fixed
set of checks in rising cost: syntax; format and automatic fixes; build or types of the touched unit; the tests the
map ties to the place; the seam's check from the joins. A failure goes back to the same writer with the failing
place. After a number of passes computed from the measured pass share the piece leaves the loop: to one fresh,
stronger session in its own copy, then to the planner. (d) A model reviewer per piece. (e) A standing error rate
and a repair pass at the end.

**Ruled out.** (a) by count 2 and by P28 and P41 (re-opened): whatever is made between a stage going bad and a check
noticing is bad, and an error is caught where it happens or it spreads. (b) by the builders' account (re-opened):
full correctness before every commit "caused major serialization". (d) as the check at the write by P45: the same
model reading again is not a second, independent look. (e) because it was built for runs of days; the owner's jobs
are minutes to hours.

**Choice.** (c). Where a codebase has no tests the sorter is what the kit brings (syntax, build or types where the
language has them, the seam checks written with the joins), and the hand-back says so.

**Why.** Process design asks no unit to be complete: the maker is run where it does right things, a sorter behind
it tells done from not done, and only what did not pass goes back, to the same maker. The loop then carries one
over the pass share of the work, about 1.11 at the redo proxy (calculation). Whatever enters a loop and cannot
leave builds up, so the way out is part of the loop. The cell's version adds two rules that are kept: a repairer
acts only at a located failure, and only a flagged piece may be made again.

**Rests on.** record: `research-tree/build/units/kit-speed/arch/LANE-F.md`; record:
`research-tree/build/units/kit-speed/arch/LANE-E.md`; record:
`docs/program/hypotheses/KIT-ARCHITECTURE-2026-12-02.notes.md`; record:
`research-tree/build/units/kit-speed/MEASUREMENTS.md`; count first: the pass share per attempt, and the share of
whole-check faults these checks would have caught; assumption: what work sent back does to the rate of a line is
analysed in no text of the learning bank, so this loop's effect on speed is reasoning to be tested.

**Refuted if.** Faults per piece found at the whole check are not fewer than with one check at the end; or the
checks at a write take longer than the redo they prevent.

### D88. Landing: batches through one check of the whole, on exactly what lands

**Depends on.** D85, D87.

**Alternatives.** (a) One join of everything at the end, by the lead. (b) A central integrator, one piece at a time.
(c) A tree of pairwise joins. (d) Passed pieces wait in one place; whenever the check is free it takes all that wait
as one batch, merges own copies (entries added to a shared list are combined), runs the whole check on exactly the
joined result, and on a failure splits the batch to name the piece; the number waiting slows new starts; the last
batch's run is the acceptance check.

**Ruled out.** (a) by P65 (re-opened: a stage that joins is starved if any of its inputs is empty) and count 15.
(b) by the builders' account of one gate with hundreds of workers queued at it; (d) becomes (b) by itself when the
check is fast. (c) because its ground in chemistry does not carry: there a failed late step loses the material; here
a failed landing is refused and loses nothing. What it offers, a failure that names its pair, the split gives.

**Choice.** (d), with the hand-back of section 3.

**Why.** Where pieces rarely clash and are mostly right, checking several together and finding the one at fault
afterwards shares the check's fixed cost. Setting the pace where work piles up, with a small stock in front, keeps
finished pieces from going stale against each other (P32). One check of the whole is the problem's own limit; here
it is the last batch.

**Rests on.** record: `research-tree/build/units/kit-speed/arch/LANE-C.md`; record:
`research-tree/build/units/kit-speed/arch/LANE-E.md`; record: `research-tree/build/units/kit-speed/arch/LANE-B.md`;
record: `research-tree/build/units/kit-speed/MEASUREMENTS.md`; count first: how often a batch fails on a fault that
belongs to two pieces.

**Refuted if.** Splitting failed batches takes longer than landing the pieces one at a time would.

### D89. The run-time decisions are a program's: greedy on what is ready, woken by events, nothing awaited as a group

**Depends on.** D85 to D88.

**Alternatives.** (a) The lead model decides, turn by turn (stock, and I). (b) A script the model writes for the job,
then frozen. (c) One fixed program of the kit. Its state is observed facts only (writes, check results, exits, free
slots); an unknown stays unknown. Its rule: whenever a slot is free and a ready place exists whose expected work
exceeds a writer's start, start it, the place with the longest run behind it first; open no new place while the
landing backlog is above its size; wake on every event; stop a writer that loops or stalls. (d) A learned scheduler.

**Ruled out.** (a) by count 15 (83 s to the next message, 3.9 s of it model time) and by the agent-systems field:
in every shipped system these decisions are the model's, and status kept by a model lags. (b) because a frozen
script cannot grow with the job. (d) because it needs the graph, the durations and a faithful simulator, none of
which exists for sessions.

**Choice.** (c).

**Why.** A dispatcher that never idles while something is ready finishes within twice the best, knowing only what
is ready; the two things that bound leaves out, the start cost and redo, are what D86 and D87 are for. Scheduling
is a rule from the present state, not a plan made once (P30). The part that decides and the part that runs are
separate in every mature job-running system the workflow field read.

**Rests on.** record: `research-tree/build/units/kit-speed/arch/LANE-A.md`; record:
`research-tree/build/units/kit-speed/arch/LANE-B.md`; record: `research-tree/build/units/kit-speed/arch/LANE-C.md`;
count first: the number of writers at which a job's time stops falling; assumption: the platform's hooks or its
script runtime let a program start, watch and wake sessions (read in its documentation; not exercised here beyond
this repository's own hooks).

**Refuted if.** The platform cannot start the next writer after a result without a model turn of a lead. Then the
wait at the join stays on the path.

### D90. Commands run beside the work, in every session

**Depends on.** D81.

**Alternatives.** (a) The session waits (two thirds of commands over 60 s ran in the foreground, count 4). (b) A
long command runs in the background; the session goes on with the next ready work and is told when it ends; a
writer blocked on an open question goes on past it with a marker, and a marker left at the end fails the hand-back.
(c) More sessions.

**Ruled out.** (a) by count 15 (15.8 % of the work time a thread waits alone; 8.7 % with the whole job idle) and
P24. (c) because a wait on the path is a delay, and capacity does not remove a delay.

**Choice.** (b). What counts as long is computed from the cost of a turn and of a switch, not chosen.

**Why.** The job-running field starts the longest task first and fills its wait. The cell goes on past a block and
repairs later, where a stall would cost more than an error. The stock tool for it exists.

**Rests on.** record: `research-tree/build/units/kit-speed/MEASUREMENTS.md`; record:
`research-tree/build/units/kit-speed/arch/LANE-A.md`; record:
`docs/program/hypotheses/KIT-SPEED-HYPOTHESIS-2026-12-01.md`.

**Refuted if.** In real runs a session mostly has nothing ready while its command runs. Then the gain is the
whole-job-idle share at most.

### D91. No trained part in the pipeline; running figures of the job itself are the only estimates

**Depends on.** D82, D89.

**Alternatives.** (a) A trained predictor of files or of independence. (b) A learned scheduler. (c) A search over the
kit's own prompts and steps, offline. (d) Running medians of the job at hand: time per place, pass share, check time.

**Ruled out.** (a): a ranker cannot prove independence; the owner's record puts learned forms beside counting;
N 8.4; D 1.2. (b): as in D89. (c): every such system needs one score, one class of tasks and thousands of whole-job
runs, and the one that rewrote a coding agent gamed its own check; it can come after the kit runs.

**Choice.** (d). So the owner's question is answered plainly: language models are the planner, the writers and the
fresh reader; a graph is the code map, read by programs; deep learning has no part now, with the condition under
which it would.

**Why.** Sizes are computed from measured rates, and stage times of a job are not known before it runs.

**Rests on.** N 8.4; D 1.2; D 7.2; record: `research-tree/build/units/kit-speed/arch/LANE-C.md`; record:
`research-tree/build/units/kit-speed/arch/LANE-B.md`.

**Refuted if.** A count shows the kit's decisions bounded by how many of a job's places the first list holds, and a
trained part beats counting plus retrieval on repositories it was never trained on.

## 5. Consistency across the decisions

- **The gate and the dispatcher (D83, D89).** A job kept in one session stays under the dispatcher's start rule, so
  a wrong early estimate is corrected by the same rule that widens any job. No second rule.
- **Early hand-out and the dear checks (D84).** A place is given away when its borders are fixed, and the joins are
  checked before work spreads. These meet at one point: the first places may start on joins not yet read by the
  fresh reader; a join it rejects cancels those places at once. That price is inside D84's "refuted if".
- **Greedy starts and the backlog (D88, D89).** The dispatcher starts whatever is ready, up to the backlog allowed
  at the landing check. The two aims pull against each other, and the job-running field says plainly that they do;
  the backlog's size is the one number that settles it and it is computed from the check's measured time.
- **Checks of another kind (D84, D87, D88).** Writers of one model err alike, so no check that counts is the same
  model reading its own work: programs at the write and at landing, a fresh session on the joins and at the end.
- **One start per run (D85, D86).** A writer pays its start once and then the warm price per place; the start rule
  of D89 compares a place's expected work with that start.
- **Loops nested by speed (D87, D88, D84).** Seconds at the write, minutes at landing, the dear loop at a changed
  join; each outer loop sees only what the inner ones cannot (P60).
- **Open between the parts.** (1) A job whose target is found while working has no joins to write at its start. It
  runs as the one-session line with read-only finders beside it until a shape is fixed; how large this share of
  jobs is has not been counted, and it bounds the whole gain. (2) Build and test load on the machine with many
  writers has one slot here (the landing check); builds at the write are limited to the touched unit. (3) The
  session limit and the plan's token windows are not addressed: tokens are reported, and a job stops cleanly at a
  window line with its kept results.

## 6. Why a breakthrough is expected

The argument, then the figures. A figure here is a count or a calculation from counts; none is a test result.

1. A job is capped either by one of the problem's own limits or by something a design put there (section 1). The
   present architecture's ceiling of 3.08 is made of three things a design put there: the lead's front in series,
   one piece per file, and one layer of helpers awaited as a group.
2. The chosen pipeline takes each of the three off the path by a mechanism a field gave and a count supports. The
   front: places are given away at each fixed border while the planner goes on, and the code's structure is ready
   before the job (D82, D84). The piece: places between joins, with open borders, so nobody waits for a largest
   piece that was fixed in advance (D85). The group: a program hands out and takes in, per result (D88, D89).
3. What stays on the path is the problem's: the shared decisions, the longest chain of true dependence, one check
   of the whole.
4. Control then moves, as the cell field's rule says it must (the shares of time on the path sum to one). The next
   limits are a writer's start, the landing check and the session limit. The design has a part at the first two
   (D86, D88) and names the third as the platform's.
5. The calculation. The earlier rounds' table, calculated from the counts in their own model of a job
   (`units/kit-speed/start/ceiling.txt`), gives the speed against stock, weighted by time:

| | all hours | 20 to 40 min (12 % of hours) | 40 to 98 min (21 %) | 98 to 240 min (22 %) | over 240 min (33 %) |
|---|---|---|---|---|---|
| the present design, as simulated earlier | 2.39 | 1.54 | 2.03 | 2.61 | 7.41 |
| its ceiling | 3.08 | 2.14 | 2.56 | 3.39 | 8.54 |
| with the front beside the pieces | 3.64 | 2.59 | 3.00 | 3.90 | 8.99 |
| with pieces twice as fine | 4.11 | 2.68 | 3.67 | 5.08 | 10.88 |
| with both | 4.83 | 3.18 | 4.39 | 6.13 | 11.62 |

   The chosen pipeline's cap lies between the third row and the fifth. Its first step stays on the path up to the
   first fixed border, so not all of the front is beside the pieces; and places may come out finer or coarser than
   "twice as fine". Where it lies in that bracket is set by the two sizes measured first.
6. Three effects are outside that arithmetic, each bounded from counts. Commands beside the work: in jobs over 98
   minutes (55 % of the hours) a quarter of the work time is a thread waiting alone on one command, so pieces there
   shorten by up to a quarter if every wait is filled (an upper limit). The sorter at the write: one redo on the
   path was the present design's largest risk (with ten pieces, 64 % of jobs have one, by count 2's arithmetic); a
   failure sent back to a warm writer costs 0.22 to 0.52 of a piece inside one run (count 2b), not a piece and a
   check on the path. The writer's start: where the counted work already holds helpers' starts (208 s for typically
   one file), a run pays it once.
7. Small jobs, plainly. For jobs under 7 minutes (3 % of the hours) and one-file jobs (14 %), no arrangement of
   sessions gives much without faster output: about 1.1 at most by calculation (waits on commands 1.8 % and
   look-ups 7.1 % of their time, removed entirely). There the gate's job is to do no harm.

**Expected.** On every class of job above 20 minutes, which together hold 88 % of the hours, a cap above the present
architecture's ceiling; over all hours between 3.6 and 4.8 times stock by the earlier arithmetic, before the three
effects of point 6. How much of its cap a design reaches is not calculated here: the present design reached 2.39
of 3.08 in the earlier simulation, and no such figure exists for this one, since nothing was simulated in this
round. **Why this counts as a change of kind and not a tuning:** the cap is no longer set by the shape of the
design. Every term left is a limit of the problem or the platform, or a measurable size with a part that acts on it.

## 7. What is new against the systems the fields read, and what is borrowed whole

"New" means: found in none of the systems whose own documents the five field sessions read (their lists are in the
field files). It is not a claim about everything published.

**New here.**
1. The run-time decisions (what starts next, how many at once, the pace, the take-in) are a fixed program's, from
   observed facts; the model is asked only for content. In every shipped or open system the agent-systems field
   read, these are a model's judgment at the moment or a person's number; code only counts and caps.
2. The unit of work is a place between written joins, claimed below the file by a program, with borders left open
   and unstarted places taken over. The cell's way of starting at many origins, carried to code; none of the
   systems read hands work out this way.
3. A place is given away as soon as its borders are fixed, while the plan is still being written, against joins
   that a program checks. The closest systems either plan the whole feature first or stream tasks with no checked
   joins.
4. Warm runs whose length is computed from the measured cost of a start against the warm price per place. The
   product's own advice ("5-6 tasks per teammate") is a hint to the model.
5. A sorter at every write that sends a failure back to the same warm writer, with a way out computed from the pass
   share. Its parts exist apart (a linter on each edit; counted retry budgets).
6. One operation written by a model and applied by a program to many places inside a job.
7. The whole as a pipeline in which each part's weakness is covered by a named other part (section 3).

**Borrowed whole, each with where it comes from.** The bound of a dispatcher that never idles (Graham; Brent; the
scheduling course notes both the workflow and code-structure fields read). Interfaces first, then parts in parallel
(the design textbook's chapter on architecture; one coding factory's architect step; a code engine's summary layer).
Add the new, move the users, remove the old; and the batch check that finds the piece at fault afterwards (the
large-changes chapter of a book on engineering at one company). Landing only what passed on exactly the joined
result; the detector of loops and stalls (one open agent framework). A check on every edit (one research agent's
interface). A map of the code from syntax alone (one coding tool's repository map; one code host's name-binding
index). Locations instead of summaries (one builder's fast searcher). A result returned to its planner as a
follow-up message (one builder's swarm). The pace set where work piles up, by a count of pieces (the manufacturing
course; the plant-control course). Send back what did not pass, with a way out (process design). Background
commands and own copies of the tree (the stock product). The exact sources are named in the five field files.

## 8. What each field gave

For each: the ideas the design takes, which of them carry the expected gain, and what the field did not give.

- **Genetics and the cell** (`LANE-E.md`). Takes: start at many places only after a template exists, with start
  places marked apart from starting, open borders and no planned partition (D84, D85); keep a worker on its stretch
  (D85); accuracy in layers that count only when independent, spent where an error is inherited (D84, D87); repair
  only at a located failure and only a flagged piece made again (D87); go on past a block with a marker (D90);
  marks that let many pieces share one check (D88); control is shared and moves when a step changes (the reading of
  the ceiling table in section 6). Carry the gain: the first two, which are the "pieces finer" row and the removal
  of the wait for the largest piece. Held behind a count: several whole candidates and a selector for the one
  serial step (D84). Did not give: any way to divide the making of the shared decisions, since the cell runs in
  parallel only what a template already fixes; any rate that holds for sessions, since its parts are cheap, alike,
  memoryless and wait for free.
- **Chemistry and chemical engineering** (`LANE-F.md`). Takes: the plan as a list of joins made backwards from the
  finished change, with a box given away once its border is fixed (D84); no hand-over along a chain of dependent
  steps, and short neighbours to one worker (D85); the maker, a sorter behind it, a way back and a way out (D87);
  one operation over many places (D85); the size decided first, level by level (D83); the pace set at the place that
  limits (D88); checks in rising cost (D87). Carry the gain: the first, which is the "front beside the pieces" row,
  and the second and fourth. Did not give: how to find the target while working; planning by many hands; two hands
  on one object (it says there should be none); figures that hold for a handful of events. Not carried: the tree of
  pairwise joins (its ground, loss that compounds, does not hold here) and a mixture of variants in one pot.
- **The structure of code and of work** (`LANE-C.md`). Takes what makes the two above runnable on code: structure
  facts from a program, in layers (D82); independence proved from declared write sets, with own copies removing
  every order that is not true dependence (D80, D85); parts that depend on summaries, and the staged change of an
  interface (D84); a batch checked together (D88); the dispatcher's bound (D89); and the verdict against a trained
  decider (D91). It carries no row of the table by itself; without it places below the file and claims by a program
  would not be possible. Did not give: any system that decides, while a model-made job runs, how to stage and
  split it.
- **AI agent systems as built** (`LANE-B.md`). Takes the record of what every builder leaves to the model and of
  what failed: a group awaited as a whole, locks kept by agents, one part with every role, one central integrator,
  decisions made inside actions, a full gate on every commit. From it: the run-time decisions in a program (D89),
  nothing awaited as a group (D88), one planner that owns the shared decisions (D84), locations instead of
  summaries (D86), and the borrowed parts of section 7. It also says what the platform gives a kit to work with.
  Did not give: any split, width or pace computed from measurement; any learned orchestration to adopt.
- **The job-running software of genetics and chemistry laboratories** (`LANE-A.md`). Thin, said plainly. It takes
  from this field: the bound of work and longest chain (also in the code-structure field); merge short tasks and
  never split blindly (D85's runs); no wait between two independent hand-outs; keep a finished result and rerun
  only the failed piece; the part that decides apart from the part that runs (D89); start the longest command first
  and fill its wait (D90). None of these carries a row of the table, and all but the last two also came from
  another field. Its one open question, workers that keep their state between tasks, is not answered: only the
  definition of a pilot was read (a placeholder that holds a resource and is given tasks late; it holds no
  understanding), and the documents on workers that keep state were never fetched. So, judged by its result as the
  owner ruled: reading the laboratories' software gave supporting structure and no idea that carries the gain; the
  two sessions on the fields themselves did.

## 9. The earlier rounds' assumptions: which the design still depends on

The list is the state file's ("Assumptions of the earlier rounds that are not facts").
1. *A job is a front, equal pieces per file and a check.* Dropped as the design's model (D80). Still inside every
   figure of section 6, which uses the earlier table.
2. *Stock is one session doing all the work in series.* Still the baseline of every figure. Real paired runs replace
   it (section 11).
3. *His past jobs stand for the jobs a kit will meet.* Still depended on for every figure; named in D81.
4. *A piece cannot be divided and is a file.* Dropped; replaced by a count that has to be made (D85).
5. *Redo is 9.6 % at 0.52 of a piece.* Used in arithmetic only, as a proxy.
6. *Never slower than stock, to the second, on every job.* Replaced by the gate of D83 and its "refuted if".
7. *What published systems do.* Now read from the systems' own documents by the field sessions; the passages this
   design leans on were re-opened here (section 13).
8. *The limit of 20 helpers.* The platform's limits differ by form (the agent-systems field lists them); the design
   takes whichever form lets a program hand out per result (D89) and reports the limit that then binds.
9. *Speed comes from scheduling helpers.* Set beside four other architectures (section 2).
10. Corrected earlier (the helper's start as overhead; look-ups as the bottleneck): the corrections are kept.

## 10. The seven measures

1. **Time taken.** Expected cap 3.6 to 4.8 times stock over all hours (calculation); about 1.0 to 1.1 on small
   jobs. Read as elapsed time from the request to a passing check of the whole, paired with stock on the same job.
2. **Throughput.** Rises with time taken; bounded by the session limit and the token windows when several jobs
   run. Read as jobs brought to a passing result per hour of the person's clock.
3. **Efficiency.** Work done over session-seconds paid falls below one as writers are added, since each pays a
   start; runs keep it above one helper per file. Reported.
4. **Token count.** Rises: every writer re-reads its own window at each call. A writer holds only its part, which
   offsets some of it. Reported, not judged.
5. **Token cost.** Reported in tokens and as a share of the plan's windows; a job stops cleanly at a window line.
6. **Quality.** Expected not lower: a check at every write, the dear checks on what every piece inherits, one check
   of the whole on exactly what lands. Read as faults found after the hand-back and the share of pieces redone.
7. **Hallucinations.** Writers get locations from a program, not summaries; a call to something that does not exist
   fails at the write where the language has a build or types; the hand-back is made from facts. Read as statements
   or code the codebase or a run does not support, counted at the checks and after the hand-back.

## 11. How it is to be tested later, and what would end it

Nothing below runs without the owner's word and a cap. Each step is judged before the next is paid for.

**Step 0: counts from the held transcripts (no model runs).** The longest chain of true dependence in past
many-file jobs (D80). The share of a job's places that are one edit repeated (D85). Whether the first turn's facts
predict a job's size class (D83). The share of jobs whose target was found while working (section 5, open point 1).

**Step 1: three small real measurements.** (1) A writer's time to its first write when handed its part of the joins
and exact locations, against a fresh helper on the same piece, several starts per arm (D86). (2) The first step on
past many-piece jobs: its length against the stock front, and how often its joins would have had to change (D84).
(3) How many places a planner names per job against the job's files (D85).

**Step 2: paired real runs.** Stock as shipped against the pipeline on the same past jobs in copies, each job at
least twice per arm (one run misleads: P70), on the owner's repositories and on at least three that are not his,
one of them without tests and one in a dynamic language. Judged per size class and never on a pooled figure alone
(D 7.3), always against stock (D 7.2): time to a passing check, faults after the hand-back, tokens reported.

**What would end it.**
- After step 0: a chain of true dependence above about half the work in most many-file jobs (D80); or most hours in
  jobs whose target is found while working.
- After step 1: a writer's start that stays above the run it is given (D86) together with a first step as long as
  the stock front (D84). The design then falls back to the grain and the front of the present one, and is not
  built.
- After step 2: on jobs over 40 minutes the pipeline is not faster than the present design would be at its own
  ceiling on the same jobs (each job's ceiling from its own front, pieces and check); or more faults after the
  hand-back than stock; or the share of jobs slower than stock exceeds what two stock runs differ by (D83).

## 12. Complexity

**Eight parts** (section 3), four of them programs with no model in them. For each, the last column of section 3
says what breaks without it; none is kept that cannot answer that.

**Fourteen rules.** (1) One session unless the limit on the gain clears a writer's start, looked at twice. (2) Give
a place away when its borders are fixed. (3) Cancel work whose join changed. (4) Start a writer when a slot is free
and a ready place's expected work exceeds a start. (5) Longest run first. (6) An idle writer takes unstarted places
of the longest remaining run. (7) A run ends at its computed length. (8) Checks at a write in rising cost. (9) A
failure goes back to its writer; after the computed number of passes the piece leaves the loop. (10) Land what
waits as one batch; split a failed batch. (11) No new place while the landing backlog is above its size. (12) A
long command runs beside the work; a marker left behind fails the hand-back. (13) Stop a writer that loops or
stalls. (14) The hand-back states facts only.

**Against the present design** (D60 to D77): gone are the gates to the second on each step, the predictor of a
piece's remaining time, top-up sessions, the lead's own lane slot, late binding of pieces to sessions and backup
copies of slow pieces. Its own method-off rows had already shown three of these to have no effect.

## 13. Every offer of the fields: used, or not used and why

The chart with one row per offer is in the notes file, section 6. Used, with the decision: E1, E2, E3 (D85); E4, E8
(D84, D87); E5 (three holds only: joins frozen, landing, hand-back); E6 (D87, D90); E7 (D87); E9 (D88); E13 marks
(D88); E14 (section 6); E16 reduced to two tiers after the writer (D87); F1, F10 (D84, D83); F3 "exact before
joining" (D87, D88); F5 (own copies, the frozen joins as the one guard: D85); F6, F15 (D85); F7 one filter for all
(D87); F8 (D85); F9, F13 (D88, D89); F11, F12 (D87); F14 (the nested loops); F16 (D87); C1 to C7, C14 (D80, D82,
D84, D85, D89); C8 (D89's start rule); C9 (D82: a change that moves no signature re-opens nothing); C10, C13 (every
model-made thing has a check that is not a model); C11, C15 (D82); C12 (planner starts the list, the map grows it);
C16 (D84); C17 (D88); W1, W3, W4, W5, W6, W7, W8 (D85, D88, D89, D90); G1 to G8, G10 to G13, G15 (D84 to D89).

Not used, with the reason:
- E10, E11 as a default (a race for the shared decisions): behind a count, by the rule in D84.
- E12's two writers on one seam, joined only if they agree: dear, and it needs one right answer.
- E13's names spaced apart; E16's capacity started ahead: small, and no count asks for them.
- E15, F4 (the next phase started early as a bet; the doubtful step first with a second route): nothing tells
  beforehand which phase is independent or which step is doubtful. The dispatcher's "longest run first" is the
  part of it that can be run.
- F2's refusal of an unbalanced cut: size is not visible before the work; balance is restored while running (D85).
- F3's tree of pairwise joins: its ground does not carry (D88).
- F7's two attempts on a small inherited step: the same as E10, behind the same count.
- C18 (regenerate instead of merging): only for the scripted operation of D85.
- W2 beyond unstarted work; W9, G14, the learned critic and the learned part of the code-structure field: D91.
- G9's build slots beside session slots: one slot only (section 5, open point 2).

## 14. What was read, and how each ground is known

- **Read whole by this session:** the briefs; the owner's words in the state file; the two method records; both
  learning files; the notes file's sections 1 to 3 (the learning bank, its 98 rules, the method); the three state
  files of the learning; the measurements file and the ceiling table; all five field files.
- **Re-opened at the source by this session** (the passages the choice leans on): the line of stages with and
  without room (transfer-line notes, slides 16 to 24, 36 to 42); the join and the equivalence of a join and a line
  (assembly notes, slides 6, 21 to 24, 36 to 40); the stage that goes bad unnoticed and "yield is a system
  attribute" (quality notes, slides 9 to 13, 52); detection where the error happens, and the three copies of one
  program (fault-tolerance chapter); the variance of an average of alike members (statistics textbook, 15.1);
  interfaces first and parts in parallel (design textbook, chapter 6); the two conditions for carrying an idea
  between fields (the analogy article). From the fields' kept texts: marking and starting of origins; the squared
  error of a proofreading step; the set of joins of a synthesis; linear against convergent and its condition;
  recycle and purge; the black box and the weak coupling; the removal of false dependence; "to prove independence
  but not dependence"; one builder's account of the slowest worker, the follow-up message and full correctness per
  commit; one factory's "4-8 LLM calls"; the definition of a pilot; the per-item form of the platform's script
  runtime. All agreed with the wording in the notes and the field files.
- **Taken from the notes file or a field file without re-opening:** every other rule and principle used. Each is a
  field or learning session's account of teaching material that session read; it is where to look, and no choice
  above rests on such an account alone except where "count first" or "assumption" stands beside it.
- **Not read:** the fields' kept teaching texts apart from the passages above (one window does not hold them with
  the rest: measured by the sessions before this one); the texts each field file lists as not read; anything on
  workers that keep state.
- **The learning bank's own gap:** what work sent back after a check does to the rate of a line is analysed in no
  text read. D87 marks it.
- Transfer of each idea from another field went through the four written steps of the analogy test (notes, section
  9); the standing after it is "worth testing", and each such part counts as new development, not as proven.

## 15. Limits

- One person's history, one machine; heavy in research, scripts and model runs. Nothing here is shown for another
  person's jobs.
- The figures of section 6 are the earlier rounds' arithmetic, in a model of a job this design no longer holds.
  They bound; they do not predict.
- Nothing was run. No part of the pipeline exists. The platform's ability to let a program take the run-time
  decisions is read from its documentation.
- The chosen design was reached by one session. No independent checker has attacked it.
