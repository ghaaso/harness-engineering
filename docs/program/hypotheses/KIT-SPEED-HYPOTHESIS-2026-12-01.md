# The Harness Kit's speed design: the work itself made faster (1 December 2026, revised the same day)

**Withdrawn in part: this is the earlier design (a lead hands file-sized pieces to helpers), superseded as the kit's
architecture on 2 December 2026 and kept as the record. Its "pass", "fail" and "result" statements are estimates from a
simulation over the sizes of the owner's past jobs, never tests. It treats a helper's 208 seconds before its first write
as overhead; that was withdrawn (that time is the helper's own work; the launch takes about 4 seconds). Its ceilings
belong to its own picture of a job. See `research-tree/build/KIT-ARCH-CURRENT.md`, section 3.**

Status: **hypothesis**, not passed. Nothing in it has been built or run. Designer session b2b897cd (Opus 5.5, kind
analyse), from the brief `research-tree/build/briefs/KIT-SPEED.md`; revised by helper B of session 470516f5 (Opus,
kind analyse) on the owner's "Yes, revise it", brief `research-tree/build/briefs/KIT-SPEED-REVISE-B.md`, with part A's
decisions (`research-tree/build/units/kit-speed/revise/PART-A.md`) folded in. The owner's words in both briefs outrank
this file. Repaired the same day (D68 to D70) by two repair helpers of 470516f5 (Opus, kind analyse) on the owner's "Yes,
repair it", brief `research-tree/build/briefs/KIT-SPEED-REPAIR.md`; the design reached is recorded in
`research-tree/build/units/kit-speed/repair/CHECKPOINT.md`, the pass criterion was fixed in the state file before the
repaired model was run. The numbers are printed by `research-tree/build/units/kit-speed/check-speed.mjs` from the counts in
`research-tree/build/units/kit-speed/measure/out/` (his held transcripts, no run) and the fork-start run
(`research-tree/build/units/kit-speed/MEASUREMENTS.md` section 6); every held job's figures are in
`research-tree/build/units/kit-speed/per-job-repair.json`.

The speed-first round (the owner, 1 December: tokens set aside, speed and throughput first) adds D71 to D77, built by
helper C of 470516f5 (Opus, kind analyse) and its successor from helpers A and B
(`research-tree/build/units/kit-speed/fast/A-TAIL.md`, `fast/B-PATH.md`); its criterion was fixed in the state file before
any design of the round and is copied below unchanged; its numbers are printed by the same `check-speed.mjs`, rewritten
for that design, into `per-job-fast.json`.

Not reached by a graph of thoughts: one designer, then two revisers on separate sources, then one repairer, each decision
weighed once against the sources each read in full.

## 0. The answer first

**Where the speed-first round stands (1 December, D77).** The speed-first design was run once on all 558 held jobs against
its fixed criterion and **did not pass**. No job is slower than stock (line 1 passes); 126 of the 203 jobs with a line above
1 reach it, 77 do not (line 2 fails; the repaired design reached 79 under the same starts). The mean speed-up moves from 1.59
to 1.70, the share of the speed limit reached from 0.73 to 0.76 at the median. Five structural causes are named under "Every
held job against the speed-first criterion" below; none has been run.

**His question on 1 December: "does the algo only work for specific 40 minte 4 hour like not generalized??"** The class
medians passed; job by job the old width rule did not. The repair decides the width online, from what a session can know
(D68), cuts the start's cost and tail where they arise (D69), and judges every one of his 558 held jobs against its own
line (D70). Result, simulated on those jobs (the criterion fixed before the run): **the repair does not pass.**

| every held job, against its own line | before (old width rule) | after (D68, D69) | after, told the true part time (no pass) |
|---|---|---|---|
| jobs with a line above 1 that reach it | 33 % (67 of 203) | 47 % (96 of 203) | 71 % (144 of 203) |
| of those within reach at the measured start | 39 % (67 of 170) | 56 % (96 of 170) | 85 % (144 of 170) |
| jobs faster than stock (of 558) | 189 | 191 | 231 |
| jobs slower than stock | 14 (all under 7 minutes) | 1 (by 0.1 %) | 0 |
| jobs paying over twice stock's session time | 10 | 40 | 50 |

By size the share reaching the line moves from 0, 47, 42, 30, 29, 0 % to 0, 29, 65, 67, 67, 22 % (under 7, 7-20, 20-40,
40-98, 98-240, over 240 minutes). The criterion fails on all three counts: one job slower than stock, 40 jobs over the
token line, 74 of the 170 jobs within reach short of their line (the median one at 0.90 of it). What causes each, and the
structural repair each points to, is in D68 and in "Every held job, against its own line" below; none of them was run.

**His question: "Isn't this supposed to be a very bare, simple, obvious assumption that we should be focusing on
speeding up the work?"** Yes. The model's own generation is 75 to 86 % of a job's time, so the work is split across
sessions that generate at the same time, codebases with no tests included.

**What the revision changes.**
- **Parts go out as a queue (D60, part A).** Part sizes are not known at the split, so every free session takes the
  next part. That keeps the line's own guarantee with no sizes known, and it corrected the first version's prediction,
  which had assumed equal groups.
- **Redo (D67, new).** 9.6 % of helpers were redone, almost all as a later edit of a file they wrote (8.8 %), almost
  none as a failed or repeated part (0.4 %). A redo goes first in the queue, to the state that already holds the part's
  reading, so it costs the part's remaining work, not the part again; it never cascades. Counted in 60 redo pairs of
  his held jobs (count 2b): a redo after its first write took 0.52 of the first run on average (0.22 weighted by the
  files the two runs share; median 0.33). The predictions use the upper figure, 0.52.
- **No tests (D63, revised).** The old rule ("running code reads the whole tree") made 83 % of pairs collide, which
  turns the job serial. The new rule asks only whether a value the landing read has changed. Safe with no tests and no
  parser.
- **The start (D61, revised).** A forked helper wrote first no sooner, finished its part sooner with the same or fewer
  tokens, from a 0.1 M lead window. It enters only as shorter parts, never as a shorter start.

**The gain against stock Claude Code as shipped (one session), per class: fresh start (208 s), parts as a queue,
expected redo included.** The last column is the repair (D68, D69), a summary only: the pass is judged job by job.

| class (median job, all threads) | pass line | no redo | expected redo, a redo at 0.52 of a part (count 2b) | parts as long as the fork's | meets on measured terms | repaired, expected redo (helpers) |
|---|---|---|---|---|---|---|
| small (235 s), any | 1.00 | 1.00 | 1.00 (not split) | 1.00 | yes | 1.00 (0) |
| 40-minute list (1,690 s), tests | 1.57 | 1.66 | 1.61 | 1.72 | yes | 1.74 (3) |
| 40-minute list, no tests or no parser | 1.60 | 1.69 | 1.66 | 1.78 | yes | 1.79 (3) |
| 4-hour list (9,125 s), tests | 5.23 | 5.57 | 4.85 | 5.07 | no | 5.89 (13) |
| 4-hour list, no tests or no parser | 5.66 | 5.75 | 5.11 | 5.35 | no | 6.19 (13) |
| one hard task | as the list, at its own group count | | | | as the list | meets at every group count |

**Where it stood before the repair.** With no redo every class clears its line. Redo decides it, and its size is now counted (count 2b,
60 redo pairs): at the upper measured size, 0.52 of a part, the small and 40-minute classes pass on measured terms and
the 4-hour classes miss by 7 and 10 %: 15 parts on 8 sessions run in two rounds, and a redo in the second round adds a
third. At the lower measured size (0.22, weighted by shared files) the 4-hour gap narrows (0.25 gives 5.31, part A); no
pass rests on it. One whole part redone from nothing after the last landing gives 1.09 and 3.66. The app lets 5
sessions work at once, so 4-hour parts run as helpers (3.52 as sessions).

## Acceptance: the seven measures, fixed before any mechanism

The objective is throughput and time taken. Efficiency is the gain divided by the sessions paid for. The other four
are limits. Every line is stated against stock Claude Code as shipped running the same job. The testing department
measures both on the same jobs.

| measure | line | basis | predicted (40-minute list / 4-hour list), repaired; job by job in the last section |
|---|---|---|---|
| time taken | stock's time divided by the job's own pass line, or less | Brent and Graham, below | 971 s against 1,076 s / 1,549 s against 1,745 s (before the repair 1,050 s and 1,881 s); 74 of the 170 jobs within reach miss |
| throughput | jobs per hour at least the line times stock's while no token window binds; at least stock's times stock tokens over kit tokens while one binds | time and token count | 1.74 / 5.89; under a binding window 0.70 / 0.74 |
| efficiency | W over paid session time at least 0.5 on every job (the repair's criterion, line 2) | a greedy schedule at width P <= W/S keeps it at 1/2 or more (05; 07 p11) | 0.70 / 0.74 (3 and 13 helpers); under 0.5 on 40 of 558 jobs |
| token count | at most twice stock's for the same job; counted once per message id | efficiency 1/2 means paid session time at most 2W | paid session time 1.43 W / 1.36 W, expected redo included; over 2 W on 40 jobs |
| token cost | the same as token count, with the model routes held (no dearer model on a part than stock uses) | tier routes | as token count |
| quality | the delivered tree passes every test stock's delivered tree passes; with no tests, it equals some order of the same changes made one at a time | machine S3; D63 | held by the machine (ALL PASS) |
| hallucinations | no result reported as verified without an observation on that exact tree; no tests means reported unverified | machine S12, E09 | held by the machine |

## The pass line per class

A greedy (list) schedule of work W and span S on P processors finishes within W/P + S (Brent, quoted in 07 p11;
Graham's chain argument, 05 pp. 1568-1571); List Scheduling keeps 2 - 1/P with no part sizes known (04 pp. 7-8, part
A). Stock is one session, so its time is W. For each class the median writing job gives W (active time over all its
threads, count 7), F (time before the first write), p (files written, the finest grain) and c (test time, zero with no
tests). S = F + (W - F)/p + c; P = min(p, floor(W/S)); the line is L = W / (W/P + S), or 1.0 where L < 1. A hard
task's finest grain is the number of groups its code's dependence allows (count 3), so its line is computed there.

| size | jobs | W (s) | F (s) | p | c (s) | P | line, tests | line, no tests |
|---|---|---|---|---|---|---|---|---|
| small | 316 | 235 | 89 | 2 | 9 | 1 | 1.00 | 1.00 |
| 40-minute | 202 | 1,690 | 192 | 5 | 19 | 3 | 1.57 | 1.60 |
| 4-hour | 40 | 9,125 | 187 | 15 | 51 | 10 (11 with no tests) | 5.23 | 5.66 |

Each held job has its own line by the same formula from its own W, F, p and c (D70).

## The repair's pass criterion (fixed by the repair helper on 2026-12-01 before the repaired model was run; not to be changed after)

Copied unchanged from the state file (`research-tree/build/KIT-SPEED-STATE.md`).

Every one of count 7's 558 held writing jobs is judged with its own W, F, p and c against its own line, which is
unchanged (S = F + (W - F)/p + c, P = min(p, floor(W/S)), L = max(1, W/(W/P + S))). T is the design's expected time in
check-speed's simulation: the start 208 s (count 5's median), each part redone with q = 0.096 (count 2) at 0.52 of a
part (count 2b), one check c on the span. a = (W - F)/p. The design passes only if all three hold:
1. Not slower than stock on any job: T <= W on all 558.
2. The token line on every job: paid session time at most 2 W (efficiency, W over paid session time, at least 0.5).
3. Every job whose line is within reach at the measured start reaches it: W/T >= L on every job with L > 1 and
   s + q·(c + 0.52·a) <= W/P. Above that bound no schedule reaches the line (any split lands a helper's part no sooner
   than F + s + a, and the last part to land carries its own expected redo); those jobs are counted by size and must
   meet 1 and 2.
Reported overall and by size (under 7, 7-20, 20-40, 40-98, 98-240, over 240 minutes), before (the old width rule) and
after: the share reaching the line, the share faster than stock, the jobs slower than stock; the class rows as a
summary. The pass rests on the rule as a session can run it (a part's time not known at the split). Printed beside it,
carrying no pass: the same rule told each job's true part time; the start drawn from count 5's measured spread.

## The speed-first pass criterion (fixed by the designer session on 2026-12-01 before any design of this round; not to be changed after)

Copied unchanged from the state file (`research-tree/build/KIT-SPEED-STATE.md`). It replaces the repair's criterion for
the speed-first round; the repair's stays above as the record of what D68 and D69 were judged by.

Every one of count 7's 558 held writing jobs is judged with its own W, F, p and c; a = (W - F)/p. T is the design's
expected time in check-speed's simulation, with every session's start drawn from count 5's measured spread (1,955
writing helpers; `measure/out/count5-start.json`, field `t`, `wrote` true), redo q = 0.096 (count 2) at 0.52 of a piece
(count 2b), and one final check c, unless a design decision replaces a term with a counted one. A term that is not
counted takes its least favourable value in the pass run (for example: every piece named only at F; backup copies of
one piece need redo together); its favourable value is printed beside, carrying no pass. The "before" figures are the
repaired design (D68, D69) rerun under the same drawn start.
1. Never slower than stock: T <= W on all 558.
2. Every job whose old line is above 1 reaches it: W/T >= L, with L = max(1, W/(W/P + S)), S = F + a + c,
   P = min(p, floor(W/S)), unchanged. Exempt only a job that no schedule reaches even with no start at all:
   q·(c + 0.52·a) > W/P. Exempt jobs are counted by size and must meet 1.
3. The score the design is chosen to raise (reported, no threshold): the share of the job's speed limit reached,
   T_lim/T with T_lim = min(W, F + ceil(p/20)·a + c) (the span with up to 20 sessions, no start, no redo): median and
   p10, overall and by size; the speed-up W/T by size; each method's share (the design with that method off).
Tokens are reported, not judged: paid session time over W and tokens per job where counted, by size. Sizes: under 7,
7-20, 20-40, 40-98, 98-240, over 240 minutes. The pass rests on the rule as a session can run it: a piece's time is not
known before one has finished; nothing a session cannot see is used.

## The time model (expected redo included)

The parts go out as a queue (part A, A1): the lead takes parts from F, helpers from F + s (s = 208 s, count 5), and
each free session takes the next part, on P* = ceil(p / ceil(p/P)) sessions. A part needs a redo with q = 0.096 (count
2). The redo is released at landing + c, goes first, and runs where it finishes earliest: its own session at rho times
the part (rho = 0.52, counted: a redoing helper's time after its first write against the first run's whole time, the
mean of 60 redo pairs in held jobs, count 2b; the earlier record figure was 0.38), or another session after a start. One redo depth: no session reads unpublished work (D67). Expected
time over 20,000 simulated jobs per row (check-speed). The fork enters only as parts 34 s shorter (MEASUREMENTS.md
section 6: three small parts, one run per arm, a 0.1 M lead window), never as a shorter start.

**After the repair (D68, D69).** The width is no longer fixed at the split. One event simulation per job (check-speed):
a pass with no redo and the 208 s start decides, every 2 s while a part is unstarted, whether to start one more helper
(D68) and records the instants; 2,000 runs per job (20,000 per class row) then replay those instants with redo as above,
every landing redone with q, and the take-back of D69. T is the last landing plus c if a helper landed a part, else W
(stock's own run). Paid session time is the lead's F and work, each helper's start and work (or its start until it was
stopped), redo, and c. Two variants carry no pass: the rule told each job's true part time, and each start drawn from count
5's 1,955 measured starts.

**The speed-first round (D71 to D77).** One event simulation per replay, decided online inside it (no pre-pass): every
session's start drawn from count 5's 1,955 starts with one shared factor per job at count 11's correlation (D76), the same
draws for every design; pieces alike at a = (W - F)/p; each landing a run on the check lane (D74), failed with q, its redo
0.52 of a piece released to its holder at the run's end. The lead works piece 1 from F as stock does; it names the pieces
only past D71's threshold; helpers start at naming and bind late (D72); held pieces merge only at D73's commit; idle
sessions follow D75. T is the end of the last run when every piece has landed and passed, or the lead's own finish if the
job never commits. 2,000 replays a job for the design and for the before; 400 for each method turned off and each variant.

## 1. The graph of decisions

D60 (width and hand-out) rests on the line. D61 (the start) and D62 (the split) feed its time model. D63 (validation
without tests) and D64 (the check) are terms of the span. D67 (redo) rests on D61, D63 and D64. D65 works inside each
session. D66 binds all of them to the built machine. The repair: D68 decides D60's width online from D61's start, D64's
check and D67's redo; D69 places each part of the overhead at its cause; D70 judges every held job against its own line.
The speed-first round, tokens set aside: D71 (when to name the pieces) gates D72 (start a helper per named piece, bind a
piece only to a ready session), which replaces D69's take-back; D73 (the commit gate) replaces D68's start-by-prediction as
what keeps a job no slower than stock; D74 replaces D64's single check c with per-landing runs on the lane; D75 orders
what an idle session takes, D67's redo first; D76 fixes the drawn terms the pass run uses; D77 judges every held job
against the speed-first criterion.

### D60. The width and the hand-out: a queue on P* sessions, helpers past 5

**Depends on.** The pass line; D61, D62; counts 7 and 8; part A, A1 and A2.
**Alternatives.** (a) The last round's blind split after the holder's 214 s. (b) Every part at once, as wide as the
token windows allow. (c) P fixed groups cut at the first write. (d) A queue at width P <= W/S, with a window that
shrinks on a codebase whose landings fail often.
**Ruled out.** (a) Most of a 40-minute job is over before the helpers exist. (b) Past W/S the extra sessions only wait.
(c) A balanced cut needs each part's time, which is not known; one group can collect the long parts (part A, A1).
**Choice.** (d). The lead names the parts and works from F; every session takes the next part when free, longest first
by an estimate (A2), a redo ahead of all (A3). The width: D68, decided online (it replaces the revision's fixed
P* = ceil(p / ceil(p/P)), the fewest sessions with the same rounds, 8 at 4 hours). No split below 2. Above 5 parts at once they run as helpers: the app refused a sixth working
session (section 6), while helpers reached 10 at once in 2 % of his jobs and 20 in two (count 8). Per repository a window
halves on each failed landing and grows by one on each published one, floor 2, ceiling P*.
**Why.** List Scheduling's 2 - 1/P needs no sizes and is tight without them (04 pp. 7-8, p20, part A). The window is
Zuul's: "if builds frequently succeed, the window should be large ... if they frequently fail, it should be small in
order to minimize waste", halved on a failure, one more on a merge, kept per queue (09).
**Rests on.** record: research-tree/build/units/kit-speed/revise/PART-A.md; record: research-tree/build/units/kit-speed/measure/out/count7-fourhour.json; record: research-tree/build/units/kit-speed/measure/out/count8-width.json
**Refuted if.** Replays of held list jobs finish later than W'/P + t_max + c, efficiency falls below 0.5, or ten
helpers at once are refused.

### D61. The start: a fork from a small lead window, the part's environment from a large one

**Depends on.** D60; the fork-start run (MEASUREMENTS.md section 6); count 6.
**Alternatives.** (a) A fresh helper that reads the code again (208 s and 1.19 M tokens to its first write, count 5).
(b) A fork that begins with the lead's whole conversation. (c) Heartbeat's promotion: the promoted branch runs "e2 |
rho | TOP", its expression in the environment captured at the fork, on a fresh stack (07 p6, p8): a fresh helper whose
first message holds the part and the lead's reads in the part's read set, not the conversation.
**Ruled out.** (b) from a large window: every call re-reads the window (cache reads 96 to 98 %), so at the lead's
median 158 K a fork making a fresh helper's calls pays 3.0 M against 1.3 M (count 6).
**Choice.** (b) while the lead's window is at most the measured 0.1 M; (c) above it; (a) where neither is available
(the subagent fork is off by a flag that needs his word). The start term stays 208 s. The fork enters only as a part
34 s shorter, never as a shorter start.
**Why.** Measured, six sessions on three parts: first write fresh 132, 66, 94 s against fork 99, 47, 126 s, no sooner;
whole part 149, 144, 430 s against 115, 93, 165 s, with fewer calls (14 against 10, medians) and the same or fewer
tokens (1.45 M against 1.32 M). Heartbeat keeps the environment, not the stack: promoting the oldest frame on a fresh
stack bounds span (07 p6), and the token cost of carrying the stack grows with its size (count 6).
**Rests on.** record: research-tree/build/units/kit-speed/measure/out/fork-run.json; record: research-tree/build/units/kit-speed/measure/out/count6-tokens.json; count first: the environment start's time and tokens from a lead window above 0.1 M
**Refuted if.** Repeated fork starts from a 0.1 M window are not sooner over the whole part, or (c) costs more tokens
per part than (a).

### D62. What is split: a list by its items, one hard task by the code's dependence

**Depends on.** D60; P3 (D40 to D49); count 3.
**Alternatives.** (a) A hard task as one session. (b) Its files grouped by the code's dependence (symbol graph where a
parser exists; imports and observed reads where it does not), each group one part of the queue.
**Ruled out.** (a) The irrevocable sequentialisation of 07 p12.
**Choice.** (b). A hard task's line is computed at the grain its dependence allows: g groups give span F + (W - F)/g + c.
Counted: jobs writing 5 or more code files fall into at least P import groups in 80 % of 40-minute and 69 % of 4-hour
jobs. Line and prediction are computed at every g from 1 to p (check-speed): at 40 minutes the prediction follows the
list's; at 4 hours it falls short at g = 6 and above, as the list does. Groups are released as the plan closes them (A4).
**Why.** A lossless split needs what the parts share decided by one of them (D 4.8). Where two files depend on each
other no schedule finishes them apart, so that span is the job's own.
**Rests on.** D 4.8; record: research-tree/build/units/kit-speed/measure/out/count3-groups.json
**Refuted if.** Held hard tasks split by dependence give landings that fail at the head more often than list parts.

### D63. No tests or no parser: validated by whether a value read has changed

**Depends on.** D62; P2 D29 (the overlap answer at the head); D64.
**Alternatives.** (a) One session. (b) The old rule: a landing's write set against what was published since its base,
running code counted as reading the whole tree (83 % of pairs meet, count 1). (c) Validation by value, in three steps.
**Ruled out.** (a) Its cost is the whole gain of the class. (b) Wrong both ways: it flags a landing that wrote what an
earlier one read, which the serial order "published, then landing" allows, and misses a landing that read, without
writing, a file published since its base. At 83 % the conflict graph is nearly complete and the job turns serial (part
A, A4).
**Choice.** (c). Landing L is serialisable after the set D published since its base exactly when every value L read is
the value it would read after D (08 p13: "the same output and ... the same effect ... as some serial execution").
1. Files: L's reads and edits (Read, Grep, Glob, Edit, Write; shell commands that only read, by their file arguments)
   against D's writes. A write set is the session's whole tree diff against its base, so shell writes are seen.
2. A command that runs code: its read set is its dependency closure where an import map exists and no import uses a
   computed name (selection by dependency map, never by prediction, c1-0403); else the files it opened, traced by the
   kit's run wrapper; else the whole tree. A read set that misses D's writes answers `no`.
3. Otherwise the command is re-run on the merged tree in the landing's prefix run (D64) and its output compared with what
   the session saw: the same, `no`; different or not repeatable, `yes` (the re-read of P2 D29).
**Why.** The granularity of a data item is a free choice (08 p2), and a command's output is one item. Only reads decide
order (08 pp. 13-14). Step 3 is the definition itself, so it holds with no tests and no parser; its re-runs sit in the
prefix run, off the waiting path except the last landing's (D64).
**Rests on.** record: research-tree/build/units/kit-design/P2-PROTOCOL.md; record: library/journal/2026-11-19/c1.jsonl; count first: share of landings answered yes under steps 1 to 3
**Refuted if.** A replay finds a published landing answered `no` whose result differs from the serial order, or a
command's file trace misses a file it loaded.

### D64. The check off the waiting path

**Depends on.** P2 D21 (Zuul's prefixes, c at once); count 9.
**Alternatives.** (a) P1's batches with bisection. (b) P2's prefix runs: each landing's run on the tip plus everything
ahead of it, started on arrival.
**Ruled out.** (a) The machine does not encode it, and bisection puts several checks on the span.
**Choice.** (b). One check is on the span: the last landing's. A failure re-runs only the runs behind it ("changes that
were expecting it to succeed are re-tested without the failed change", 09); the failed part goes back as a redo (D67).
c is 19 s at 40 minutes and 51 s at 4 hours (several runs; a full run is 3.1 s median, count 9).
**Why.** A prefix run tests the change "exactly as it is going to be merged" (09), so the runs overlap the work.
**Rests on.** record: research-tree/build/units/kit-design/P2-PROTOCOL.md; record: research-tree/build/units/kit-design/machine/check-output.txt
**Refuted if.** Prefix runs wait on each other so that more than one check stands on the span.

### D65. Inside a session: long commands off the session's path

**Depends on.** Count 4.
**Alternatives.** (a) Stock's way. (b) A command that will outlast the model's next step runs in the background.
**Ruled out.** (a) Two thirds of commands over 60 s ran in the foreground (median 144 s); work went on meanwhile in
17 % of them, against 92 % of those started in the background (count 4).
**Choice.** (b), the stock background tool. It carries no pass: the time model keeps shell time inside W.
**Why.** Overlap removes a wait only where other work fills it, which the queue provides.
**Rests on.** record: research-tree/build/units/kit-speed/measure/out/count4-long.json; assumption: the commands are independent of the next part
**Refuted if.** Background commands in replays finish after the session needed their result as often as not.

### D66. Tokens and quality held by the built layer; the five disagreements resolved

**Depends on.** P1, P2 (the machine), D60 to D65, D67.
**Alternatives.** (a) New limits for speed. (b) The one account, the one commit point and the machine, unchanged.
**Ruled out.** (a) The built layer already bounds spend at (1 + alpha)·U + E and checks it in every reachable state.
**Choice.** (b). E takes P2's value (w0 - 1)·(r_start + r0) + w0·c_call, so splits open at once. The check term takes
P2's form (D64). A clash is a failed landing with its resolution diff carried to the session. A helper's unlanded item
after a stop goes to the holder (P2 D28). The selected check, the closing full run and the time clock stay outside the
machine and carry no pass. D63 and D67 change the overlap answer and who redoes, both inputs; no row changes.
**Why.** Every change to the machine needs its checker re-run. Settling on the machine's side keeps ALL PASS.
**Rests on.** record: research-tree/build/units/kit-design/machine/check-output.txt; record: research-tree/build/units/kit-design/P2-PROTOCOL.md
**Refuted if.** The checker, re-run by check-speed.mjs, does not print ALL PASS.

### D67. Redo: first in the queue, from the state that holds the part, one depth, the tail cut by restarts

**Depends on.** D60, D61, D63, D64; count 2; part A, A3.
**Alternatives.** (a) Redo as a new part from nothing (1.09 and 3.66 when it falls after the last landing). (b) The
redo first in the queue, given to the state that already holds the part's reading: the session that wrote the file, or a
fork of it if it has ended. (c) Restarts with a cutoff for parts that run long (10).
**Ruled out.** (a) It pays the reading again on the critical path. Luby: "because of the overhead involved in the first
step, it is always better to continue the first run ... than to stop and return to the beginning" (10 p6).
**Choice.** (b) for every redo, (c) only for the tail. A later edit of a file a part wrote (8.8 % of helpers) and a
landing answered `yes` or failed go to the head of the queue and to the session that finishes it earliest, which is its
own if free soonest; a new session only if none is free within a start (part A, A3: ski rental, 03). The redo never
cascades: each session reads only published work, so no landed part depends on an unlanded one (08 p9, cascadeless).
When the other parts have landed and one runs past a cutoff, a second copy starts from the lead's state on an idle slot
and the first to land is kept; cutoffs follow Luby's universal sequence (1, 1, 2, 1, 1, 2, 4, ... units), within
O(l log l) of the best fixed cutoff with nothing known of the distribution (10 p9).
**Why.** In the queue, at the counted rho = 0.52 (count 2b), it brings the 40-minute list to 1.61 (line 1.57) and the
4-hour list to 4.85 (line 5.23); a redo from nothing in today's jobs took 0.77 of the first run at the median and 1.14
on average (count 2b), which the holding state saves. Luby needs the run to be right when it stops, which only a checked landing gives, and a long tail: the
fresh start's p90 is 3.2 times its median (count 5). Without a tail restarts only cost (10 p6).
**Rests on.** record: research-tree/build/units/kit-speed/measure/out/count2-redo.json; record: research-tree/build/units/kit-algorithm/REPAIRS-MERGED.md; record: research-tree/build/units/kit-speed/measure/out/count2b-redo-size.json
**Refuted if.** Replays show a redo from the holding state taking longer than 0.52 of a part, or a redo forcing another.

### D68. When to split and how wide: online, one more helper while it brings the expected finish forward

**Depends on.** D60 (the queue), D61 (the start), D64 (the check), D67 (redo); the line; counts 5, 7 and 8.
**Alternatives.** (a) The revision's rule, P = min(p, floor(W/S)), fixed at the split. (b) The best width chosen once at
the split from an estimate of W. (c) Heartbeat's promotion alone, its period set to the start (07 p8). (d) Online, at
every moment: start one more helper when the predicted expected finish with it is earlier than without it.
**Ruled out.** (a) It ignores the start: it split 21 jobs under 7 minutes, 14 of which came out slower than stock, and it
held 4-hour jobs to two rounds on 8 sessions. (b) A part's time a = (W - F)/p spreads by a factor of 4.2 across held jobs
(median 98 s) and barely follows what a session holds at the split (rank correlation 0.16 with F, 0.24 with p); a width
fixed once is irrevocable, and 07 p12 shows irrevocable sequentialisation harming span and oracle-guided scheduling
failing where sizes cannot be predicted, which is this case. (c) With the period equal to the start, sessions roughly
double every two starts; the last 4-hour helpers would join about 15 minutes in, each paying a start for little work.
**Choice.** (d). Every 2 s while a part is unstarted, the lead predicts the finish two ways, with one more helper and
without: a list schedule of the unstarted parts on the sessions (the lead free at its part's estimated end, a starting
helper at its spawn plus s, then its reserved part), plus one check c, plus the expected redo of the last landings,
sum over landings sorted latest first of q(1 - q)^(k-1)·max(0, L_k + c + 0.52·â - T_land). The lead alone has no c and
no redo: that is stock, so the job is split only when the prediction beats stock's own time. The part time â: before any
part has finished, the time the lead has spent on its current part, its remaining taken as 0 (a lower bound when the parts
of one list are alike); after, the mean of finished parts. A new helper reserves the farthest unstarted part (heartbeat's
oldest frame, 07 p6, p8). The lead never waits (D69's take-back). At most 20 sessions at once (count 8). Needs at the split
F, p, c, s, q and rho (history counts of any person's jobs), not W.
**Why.** Ski rental (03): pay a fixed cost only when the evidence has matched it; the fixed cost is the start, the check
and the expected redo, the evidence the work left at a part time that is never overestimated. In time, one more session
pays when the work left R exceeds n·s (n sessions working); heartbeat's work bound (1 + tau/N, 07 p3) is the same
amortisation. With the take-back no part lands later than in the serial run, and the check and redo are inside the
prediction, so a split is never expected to be slower than stock. 07 p2: split lazily, when work is seen to remain.
**Rests on.** record: research-tree/build/units/kit-speed/measure/out/count7-fourhour.json; record: research-tree/build/units/kit-speed/measure/out/count5-start.json; record: research-tree/build/units/kit-speed/measure/out/count8-width.json; record: research-tree/build/units/kit-speed/repair/CHECKPOINT.md; assumption: the parts of one list take alike time (the time model's own; their spread inside one job is not counted)
**Refuted if.** On held jobs under the fixed criterion: a job slower than stock, a job paying over 2 W, or a job within
reach short of its line. **Run on 1 December: refuted on all three, each at a structural cause; no repair below was run.**
- *Over 2 W on 40 jobs.* The derivation "paid at most W + n·s < 2W" is a capacity argument; the time test compares the
  latest landing, a maximum. A helper that takes one part cuts the maximum by up to a part while paying a whole start, so
  where parts are shorter than a start (71 % of held jobs) the time test starts helpers the token line forbids: the 40
  jobs have parts of 43 to 110 s and up to 19 helpers, paying up to 3.0 W. Repair at the cause: the token line inside the
  rule, a constraint beside the time test: a helper starts only while the starts paid, its own included, stay within the
  work left at the estimate ((n + 1)·s at most the unstarted parts times â), ski rental's own condition applied to tokens.
- *One job slower than stock*, 553 s with 4 parts, at 1.001 of stock: a helper was started on a predicted gain under a
  second. The prediction's expected redo approximates the replay's (a redo can itself be redone, or go to another
  session after a start), so a near tie can fall on the wrong side. Repair: the redo term at its upper value, so a start
  needs a gain larger than what the approximation can miss.
- *74 of the 170 jobs within reach short of their line* (the median at 0.90 of it). Before a part lands the rule waits
  for evidence, so helpers start later than in a schedule that knew the part time. Told the true part time the same rule
  reaches 85 % of them; with the lower bound 56 %. The loss is largest at 7 to 20 minutes (33 % against 90 %), where a job
  has few parts and the wait is a large share of it. 9 of the 74 need more than 20 sessions at once. Repair at the cause:
  a better estimate of a part's time at the split than the lower bound; since F and p barely predict it, from the part
  itself. Count first: the rank correlation of a held helper's part time with the size of the read set its brief named.
- *Set aside for the speed-first round.* The owner, 1 December: "I think we should ignore the token cost, do proper
  performance engineering here". The token line (paid session time at most 2 W) is therefore not judged in this round,
  only reported, and its repair above (the token line inside the rule) is not part of D71 to D77. The other two causes
  are answered there: the near tie by D73's gate at upper values, the wait for evidence by D72's start at naming.

### D69. The overhead at its causes: the start amortised and overlapped, its tail taken back, rounds set by D68

**Depends on.** D61, D67, D68; counts 5 and 6; the fork-start run (MEASUREMENTS.md section 6).
**Alternatives.** The start: (a) as before; (b) helpers started while the lead does its front F, before the parts are
named (the generic share of a start); (c) amortised (D68) and overlapped: the lead keeps working while a helper starts,
and a free session takes back a part whose helper is still in its start (first to land kept, that helper stops). The tail
and rounds: (d) loop scheduling's shrinking blocks at the end; (e) one part per take, longest first, the number of rounds
set by D68. Redo in the last round: (f) a rule of its own; (g) weighed in D68's prediction, D67 unchanged.
**Ruled out.** (b) as a pass term: its assumption is a generic start (a thread's stack is the same for every task), and a
session's start is mostly its part's reading: the fork holding the lead's whole context wrote first no sooner (99
against 94 s). Only the generic share (app start, the repository's rules) could run during F; it is not counted, and it
costs a fresh helper's first window (58 K, count 6) per helper even when the job never splits. (d) Blocks shrink because
each hand-out costs; here the cost that matters, the start, is paid once per session, so one part per take is already the
smallest block. (f) Redo is a term of the finish; a rule of its own would count it twice.
**Choice.** (c), (e), (g). At 4 hours the median job's 15 parts go to 13 helpers, one part each, while the lead does
two, in place of 8 sessions in two rounds.
**Why.** The field is thread creation cost in work stealing (07's tau); its answer, taken whole: amortise the cost against
the work (D68) and keep the parent working while the child starts (07 p8). The start's long tail (count 5: p90 661 s
against a median of 208 s) is cut by the take-back: no part waits on a start longer than the serial run would. With each
start drawn from the 1,955 measured starts (a variant, no pass) the rule reaches the line on 52 % of the jobs within reach
against 56 % at the median start, and no job is slower than stock.
**Rests on.** record: research-tree/build/units/kit-speed/measure/out/count5-start.json; record: research-tree/build/units/kit-speed/measure/out/count6-tokens.json; record: research-tree/build/units/kit-speed/MEASUREMENTS.md; count first: the share of a helper's reads before its first write that the lead had also read (held transcripts, no run)
**Refuted if.** A taken-back part lands later than its helper would have, or that count finds the generic share of a
start large enough to move a job's line while its tokens stay inside 2 W. Not counted: the measured start (time to first
write) includes the part's own reading, which a also holds, so the model charges some of it twice; the predictions are
pessimistic by that much and no pass rests on it.

### D70. The acceptance: every held job against its own line

**Depends on.** The line; D68; count 7.
**Alternatives.** (a) The class medians: a pass at the median job of each class. (b) A share of jobs reaching their
line, set as a threshold. (c) Every job against its own line, with a proven bound separating the jobs no schedule lifts.
**Ruled out.** (a) An aggregate hides where a model fails (D 7.3: "Aggregate metrics can hide that a model is great on
weekdays but terrible on weekends"); the revision passed at the 40-minute median and reached the line in a third of the
jobs it split. (b) A threshold is a preference, not computed from the measures.
**Choice.** (c), with stock as the baseline every job is held to (D 7.2: always benchmark against the naive forecast;
here the naive run is one session, always available by not splitting). The criterion is in its own section above; it
was fixed before the repaired model ran and is not changed after.
**Why.** The bound: a split lands a helper's part no sooner than F + s + a, and the last part to land carries its own
expected redo, so where s + q·(c + 0.52·a) exceeds W/P no schedule reaches the line; 170 of the 203 jobs with a line
above 1 are within it (none of the 21 under 7 minutes). Judging each job by its own W, F, p and c is what makes the result
a statement about jobs of any size and not about three medians.
**Rests on.** D 7.3; D 7.2; record: research-tree/build/KIT-SPEED-STATE.md; record: research-tree/build/units/kit-speed/per-job-repair.json
**Refuted if.** A schedule is found that reaches a line the bound calls out of reach.

### D71. When to name the pieces: once the part time seen passes a threshold computed from the design itself

**Depends on.** D72 (what naming starts), D73 (the gate that keeps the fallback), D74 (the lane); counts 5, 11 and 12a;
the speed-first criterion.
**Alternatives.** (a) Every piece named at F, one line a piece (helper B's B2 as written; g = 1.0 s a piece, count 12a).
(b) Pieces handed out as the lead names them during the front (count 12a's favourable spread). (c) No naming step: D68's
online start, one helper at a time when its prediction gains. (d) The lead works piece 1 from F as stock does and names
the remaining pieces once its estimate of the part time, â (the elapsed time on its current piece, a lower bound, then
the mean of finished pieces), reaches A*(U): the smallest part time at which naming now, with U pieces left, beats
stock's U·â in expectation by two standard errors over 400 replays of the design itself.
**Ruled out.** (a) Naming is paid on the lead's own path, which is the stock path: a job that never commits then ends at
W + (p - 1)·g, later than stock, which criterion 1 forbids; the loss is seconds, but it falls on exactly the jobs a split
cannot help. (b) Its spread is counted small (first-to-last naming gap median 26 s, 14 s a piece), and every piece named
at F is the criterion's least favourable value; the naming cost is printed beside at 20 s a piece (count 12a's p90).
(c) It waits for evidence before each start: in the repair's run 74 of the 170 jobs within reach fell short of their
line for that reason (D68).
**Choice.** (d). The threshold depends only on U, the job's c_run and g, all known at that moment; it is computed once
per triple by bisection over part times from 0.5 s to 40,000 s and kept; where no part time passes, the lead never names
and the job runs as stock.
**Why.** The field is online algorithms (ski rental, 03, through D68): an irrevocable cost is paid once the evidence has
matched it. The irrevocable cost here is the naming on the stock path and, after a commit, the check and the redo; the
evidence is â. Until a piece finishes â is a lower bound of the true part time, and the gain of naming rises with the
part time, so naming when â passes A* means the true part time has passed it too. The assumption that fails for
sessions: ski rental knows the price of buying; here the gain of naming depends on starts drawn from a heavy tail, so
the price has no closed form and is the design's own expected time over replays, which is why the threshold is computed
by simulating the design rather than derived.
**Rests on.** record: research-tree/build/units/kit-speed/measure/out/count12-path.json; record: research-tree/build/units/kit-speed/measure/out/count5-start.json; record: research-tree/build/units/kit-speed/fast/B-PATH.md; assumption: the gain of naming rises with the part time (the threshold is the smallest passing part time), and the table is computed without the in-piece test stretch of D74
**Refuted if.** In the pass run a job's expected time is later than stock's because it was named and never committed; a
job's expected time rises as its part time rises past A*; or with the gate off (every piece named at F) no job is slower
and none loses its line (then the gate costs reach for nothing).

### D72. Start at naming, bind late: one helper per named piece, a piece bound only to a session that is ready

**Depends on.** D71; D60 (the queue); D67 (redo); counts 5, 8, 11 and 12b; helper A's A2, helper B's B1.
**Alternatives.** (a) D68's online start with D69's take-back. (b) B1 as written: at naming one helper per piece, each
reserving a piece from the far end at spawn; a straggling start taken back by a free session. (c) Copies of a starting
piece on new sessions (backup requests). (d) At naming one helper per named piece up to the cap (min(U, 19), the lead
the twentieth); no piece reserved: a session takes the far-end unstarted piece when it is ready, the lead works front to
back; after the commit, one more session is started while a piece is unstarted and a seat is free if the predicted finish
with it is earlier, a starting session predicted ready at now + m(its elapsed start), m from count 5's rows (A2's
residual), each such top-up costing the lead g.
**Ruled out.** (a) The start sits on the path after the wait for evidence (D68's third cause), and D69's take-back as
built picks the helper by its true ready time, which no session can see (the criterion: nothing a session cannot see is
used). (b) A reservation made at spawn leaves a piece behind a long start while another session is ready; the take-back
must then guess the longest start from elapsed time and throws away a session about to be ready. (c) At the criterion's
least favourable value a copy shares the start (concurrent siblings' log starts correlate at 0.94, count 11), so it buys
nothing.
**Choice.** (d). Top-ups wait for the commit, since before it a spawn costs g on the fallback path.
**Why.** The field is speculative execution (Zuul runs ahead assuming success and discards what fails, 09) and the
pull queue of work stealing (07): with tokens free the start is no longer a cost in the measure judged, so it is bought
as soon as the pieces exist, and only what can make a job slower than stock (the check and the redo) waits behind D73's
gate. Binding at readiness leaves the slowest start without work, chosen by events, not by an estimate. The residual m(t)
rises past about 150 s (293 s at 104 s, 347 at 400, 437 at 661): a start that has run long is expected to run longer, so
the top-up rule answers a long start with another session, which is LATE's "farthest finish first" in the one variable a
session sees. The assumption that fails for sessions: a worker's start is generic. A session's start may hold its
piece's own reading, which no binding can move earlier; count 12b finds read calls a median 10 % of a helper's time
before its first write and reads of files the lead had read a median 0 %, so the start is mostly the model's own time;
the least favourable split (the whole start is piece reading) is printed beside.
**Rests on.** record: research-tree/build/units/kit-speed/fast/A-TAIL.md; record: research-tree/build/units/kit-speed/measure/out/count5-start.json; record: research-tree/build/units/kit-speed/measure/out/count8-width.json; record: research-tree/build/units/kit-speed/measure/out/count11-concurrent.json; record: research-tree/build/units/kit-speed/measure/out/count12-path.json
**Refuted if.** Under the same draws pieces land later with late binding than with binding at spawn and the take-back by
elapsed start (the method row "late binding off"); the start is found to be mostly piece reading (then neither binding
nor take-back cuts the tail, only more sessions do); or the app refuses 20 sessions at once.

### D73. The commit gate: held pieces merge only when the finish with the helpers, at upper values, beats the stock path

**Depends on.** D71, D72, D74; D67 (redo); counts 2, 2b and 12c.
**Alternatives.** (a) Each landing merged as it comes. (b) D68's time test before each start, the check and the redo
inside the prediction. (c) B1's gate: while nothing is merged the lead keeps the stock path, front to back, skipping none
and never waiting; finished helper pieces are held; at every event T_stock (the lead's own finish at â) is compared with
T_up, the list schedule of the pieces not yet done on the lead and the helpers past their start only, plus the lane's
wait, plus c_run, plus D68's redo sum with c replaced by 2·c_run and divided by 1 - q; the commit is made when T_up is
below T_stock and, while â is the lower bound, the gain does not fall as the part time rises. It is then irrevocable.
**Ruled out.** (a) A landing commits the job to the final check and the redo; where a piece is shorter than those the
split ends later than stock (the old fixed rule lost 14 jobs to stock this way). (b) It buys the start only after
evidence, the wait D72 removes.
**Choice.** (c), as helper B specified it. A job never committed ends at the lead's own finish.
**Why.** Thread-level speculation and Zuul's gating: run ahead, keep only what is known to help, squash the rest. Every
term of T_up is at its upper value (sessions still starting left out, a failed run costing a second run to tell which
piece failed, a redo that fails again), so a commit is never expected slower than staying on the stock path, and the
stock path is stock's own time plus only the naming D71 allowed. 07 p12: irrevocable decisions made before sizes are
known harm the span; the commit is the one irrevocable decision, and it is made after evidence.
**Rests on.** record: research-tree/build/units/kit-speed/fast/B-PATH.md; record: research-tree/build/units/kit-speed/measure/out/count2-redo.json; record: research-tree/build/units/kit-speed/measure/out/count2b-redo-size.json; record: research-tree/build/units/kit-speed/measure/out/count12-path.json
**Refuted if.** A held job ends later than stock in expectation in the pass run, or with the gate off (merged as landed)
no job is slower (then it protects nothing and only delays merges).

### D74. The check: per-landing prefix runs on the lane, the last run the final check, one slot kept for the lead

**Depends on.** D64; D67; D73; counts 7, 9 and 12c; the lane's four slots (r57-0159).
**Alternatives.** (a) One check of length c, the job's summed test time, after the last landing; redo released at
landing + c. (b) Zuul's dependent pipeline: each landing a run on the tip with everything ahead of it; a free slot runs
over all waiting landings (a prefix), so the last landing's run is the final check, c_run long (the job's own longest
full run, count 12c; c where it ran none). (c) (b) with the final run split into the slots by test file. (d) (b) with
only the tests the change reaches (Ekstazi). (e) (b) with one slot kept for the lead's in-piece tests until the commit.
**Ruled out.** (a) c sums several runs (count 12c: c median 20.6 s against a longest full run of 7.7 s), all of it after
the last landing. (c) Shards are counted on one suite of this repository only (each shard 1.06 to 1.15 of its time
alone); printed beside, no pass. (d) Ekstazi's end-to-end time was 9 % to 138 % of running all tests, every slowdown on
suites under a minute, and the held full runs take seconds (count 9); it also needs a map from an earlier run.
**Choice.** (b) with (e), K = 4. A failing landing's redo goes to its holder at the end of its run, plus one more run if
that run covered more than one landing. Before the commit, in-piece tests stretch a helper's piece by
1 + (c/W)(max(1, n/3) - 1) with n helpers working (all testing at once, the least favourable value); the lead's pieces
are not stretched.
**Why.** The field is continuous-integration gating (Zuul, 09): runs overlap the work, and a prefix run covers every
landing ahead of it, so a landing waits at most one run. The assumption that fails: Zuul's queue holds independent
authors' changes; here the pieces are one job's and a failure is a redo for a holder still alive, so it is sent back at
once. The kept slot is helper C's addition: without it the helpers' in-piece tests would stretch the lead's pieces too,
and the stock path, which D73 promises never to exceed, would itself grow (helper B's spec set T = W there while the
stretch applied).
**Rests on.** record: research-tree/build/units/kit-speed/measure/out/count12-path.json; record: research-tree/build/units/kit-speed/measure/out/count9-check.json; record: research-tree/build/units/kit-speed/fast/B-PATH.md; assumption: K = 4 and the shard factor hold on this machine and this repository only (r57-0159)
**Refuted if.** Two runs at once on the lane slow each other beyond 1.15 here; a final run on the merged tip fails where
every per-landing run passed more often than q; c_run understates the merged suite; or with the lead's slot shared (the
method row) no job is slower and none loses its line.

### D75. Idle sessions: one order, redo first, no copies in the pass run

**Depends on.** D67; D72; D74; helper A's A1, A3 and A4, helper B's B4.
**Alternatives.** (a) D69's take-back. (b) A copy of the piece predicted to land last on an idle seat (LATE's choice, at
most one copy, the first landing kept). (c) Copies of every piece from the start (Dolly) or of all pieces still running
near the end (MapReduce). (d) A free session takes, in order: its own released redo; another's released redo if it
finishes sooner than the holder would (a fresh session paying its start); the far-end unstarted piece; else it stays on
its seat for redo until the last piece has landed. The first landing of a piece id is kept, a later one dropped unread.
**Ruled out.** (a) Replaced by D72's late binding. (b) and (c) as pass terms: no piece ran twice in the held jobs, so how
two copies' times relate is not counted; at the least favourable value copies take the same time and redo together, so
a copy never lands first and only takes a seat. (c) also halves the pieces twenty seats can run. (b) is printed beside,
each copy's work drawn from count 11's spread.
**Choice.** (d).
**Why.** Mantri's rule: a copy helps only where the slowness belongs to the session, not to the work; with alike pieces
and the start handled by D72, nothing is left for a copy in the pass run. Redo comes first because a redo on the path
delays the job's end directly (D67). Keeping the first landing of each piece is MapReduce's atomic commit: one execution
per piece, so the published tree equals a serial run with that output. The assumption that fails for sessions: copies
straggle independently (Dolly); two sessions given one brief share what the piece asks.
**Rests on.** record: research-tree/build/units/kit-speed/fast/A-TAIL.md; record: research-tree/build/units/kit-speed/measure/out/count2-redo.json; record: research-tree/build/units/kit-speed/measure/out/count11-concurrent.json; assumption: copies of one piece take the same time and redo together (the criterion's least favourable value; no piece ran twice)
**Refuted if.** A measured run of two concurrent copies of held pieces finds their times far apart (rank correlation near
0, a spread like count 5's): then copies earn a pass term; or a replay commits a piece id twice or publishes a dropped
copy's file.

### D76. The drawn terms of the pass run: starts with a shared factor per job, pieces alike, the same draws everywhere

**Depends on.** The speed-first criterion; counts 5 and 11.
**Alternatives.** Starts: (a) independent draws from count 5 (the criterion's frame); (b) one shared factor per job at
count 11's correlation of concurrent siblings' log starts (0.94, 90 % interval 0.87 to 0.97), through a Gaussian copula
on count 5's marginal; (c) the start fixed at the median, 208 s. Pieces: (d) alike, a = (W - F)/p; (e) spread as count
11 counts it (p10 0.82, p90 1.19 of the group median; a lognormal fitted to the two). Comparison: (f) fresh draws for
each design; (g) common random numbers, the same draws for every design, method row and variant.
**Ruled out.** (a) Count 11 finds the correlation far from zero, so independence would be a favourable uncounted value;
printed beside. (c) Hides the tail the design is built to cut; printed beside. (e) Fitted to two quantiles of 24 groups,
and the criterion fixes a = (W - F)/p; printed beside, with and without copies. (f) Adds draw noise to every comparison
between rows.
**Choice.** (b), (d), (g). The "before" is D68 and D69 as built, rerun under the same draws (the take-back by true ready
time); the take-back by elapsed start, which a session can see, is printed beside it.
**Why.** A correlated start is what removes the gain of starting several sessions at once (when one start is long its
siblings' are long too), so the counted correlation is the value to use; count 11's siblings had equal descriptions and
probably one brief, so it is an upper value, the least favourable side (MECHANISMS-DATA.md 1.2: all of the data is still
a sample, here a convenience one). Common random numbers make a difference between two rows a difference of designs,
not of draws.
**Rests on.** record: research-tree/build/units/kit-speed/measure/out/count5-start.json; record: research-tree/build/units/kit-speed/measure/out/count11-concurrent.json; record: research-tree/build/KIT-SPEED-STATE.md
**Refuted if.** A measured correlation of the starts of sessions that share no piece falls near 0 (then independence is
counted and becomes the pass run's), or the counted work spread changes a job's pass (the "work spread" row).

### D77. The acceptance: every held job against the speed-first criterion, each method's share shown

**Depends on.** D70; D71 to D76; count 7.
**Alternatives.** (a) The repair's criterion (D70's, the token line included). (b) The speed-first criterion, fixed
before any design of the round: never slower than stock, every job with a line above 1 reaching it, the share of the
speed limit reached reported.
**Ruled out.** (a) The owner set tokens aside for this round; a criterion that judges them would choose the design by the
measure he deferred.
**Choice.** (b), on all 558 held jobs, 2,000 replays each for the design and for the before. Criterion 3's "each method's
share" is the design with one method off at a time (eager start, the commit gate, per-landing runs, late binding, the
residual predictor, top-ups, the naming gate, the lead's slot), 400 replays each over the same draws, beside the design
over those same 400. The variants (starts independent, the start all piece reading, the counted work spread with and
without copies, shards, naming 20 s a piece, a warm pool 10 % shorter, the start fixed at 208 s, the true part time told,
pieces doubled) are printed beside and carry no pass. Tokens are reported as paid session time over W, by size.
**Why.** As in D70: an aggregate hides where a design fails, and stock, always available by not splitting, is the
baseline every job is held to. The method rows show which mechanism buys what, which one pass line cannot.
**Rests on.** record: research-tree/build/KIT-SPEED-STATE.md; record: research-tree/build/units/kit-speed/measure/out/count7-fourhour.json; record: research-tree/build/units/kit-speed/check-speed.mjs
**Refuted if.** A job fails criterion 1 or 2 in the pass run, or a schedule is found that reaches a line the exemption
calls out of reach.

## Consistency across the decisions

- The line holds only the job's work and span. The start (D61), expected redo (D67) and the last check (D64) are the
  design's costs, inside the prediction.
- D63 and D67 change inputs of the machine (the overlap answer, who redoes), not its rows (D66).
- The token line: paid session time with expected redo is 1.43 W at 40 minutes and 1.36 W at 4 hours at the class
  medians (1.32 W and 1.23 W before the repair), against 2 W; job by job it is broken on 40 jobs (D68). D61 keeps the
  fork where its tokens were measured equal or lower; a second copy of a straggler (D67) is paid from the margin.
- D60's window halves on a failed landing, so where redo is far above 9.6 % the waste shrinks first.
- D68's width and D60's window both bound the sessions; the smaller rules. D69's take-back and D67's restarts of a
  straggler act on different ends: a start that has not produced a session, a session whose part runs long.
- D70 replaces the class medians as the pass; the class rows stay as a summary.
- The speed-first round: D77 replaces D70's criterion for this round, without the token line. D72 starts the helpers and
  D73 alone decides whether their work is used, so the start is bought early and only the check and redo wait for
  evidence; D71 keeps the one cost paid before that evidence, the naming, off every job that cannot gain. D74's runs
  replace D64's one check c; D67's redo keeps its holder, released at the end of the run that found it. D75 leaves no
  place for D69's take-back or for copies in the pass run; both stay as rows printed beside.

## Classes that do not reach their line on measured terms

At the class medians every class now meets its line after the repair (40-minute 1.74 and 1.79 against 1.57 and 1.60;
4-hour 5.89 and 6.19 against 5.23 and 5.66; a hard task at every group count). Before the repair the four 4-hour rows
missed (4.85 and 5.11): 15 parts on 8 sessions ran in two rounds. The misses are now job by job, below.
- One whole part redone from nothing after the last landing: 1.09 and 3.66 before the repair (the 0.4 % of failed or
  repeated parts).
- 4-hour run as sessions: 3.52 at the app's 5 working sessions; helpers only (D60).

## Every held job, against its own line (the repair's result, D70)

check-speed, 2,000 simulated runs per job, every one of count 7's 558 held jobs with its own W, F, p and c. "Reach" is
the jobs reaching their own line, of those with a line above 1 and of those within reach at the measured start; faster
and slower are of all jobs in the row.

| job size | jobs | line above 1 | within reach | before: reach | before: faster / slower | after: reach | after: faster / slower | after, true part time: reach |
|---|---|---|---|---|---|---|---|---|
| all | 558 | 203 | 170 | 33 % (39 % in reach) | 189 / 14 | 47 % (56 % in reach) | 191 / 1 | 71 % (85 % in reach) |
| under 7 minutes | 227 | 21 | 0 | 0 % | 7 / 14 | 0 % | 0 / 0 | 0 % |
| 7 to 20 | 144 | 55 | 48 | 47 % | 55 / 0 | 29 % | 49 / 1 | 78 % |
| 20 to 40 | 80 | 48 | 43 | 42 % | 48 / 0 | 65 % | 59 / 0 | 81 % |
| 40 to 98 | 67 | 46 | 46 | 30 % | 46 / 0 | 67 % | 50 / 0 | 89 % |
| 98 to 240 | 30 | 24 | 24 | 29 % | 24 / 0 | 67 % | 24 / 0 | 79 % |
| over 240 | 10 | 9 | 9 | 0 % | 9 / 0 | 22 % | 9 / 0 | 22 % |

Against the fixed criterion: line 1 fails (one job, 553 s, at 1.001 of stock), line 2 fails (40 jobs over 2 W; 10 before
the repair), line 3 fails (96 of the 170 jobs within reach reach their line). Under 7 minutes the repair does what it was
built for: no job is split that cannot gain, and none is slower than stock. From 20 minutes up the share reaching the line
roughly doubles. At 7 to 20 minutes it falls, the cost of waiting for a part to land before trusting its time (D68). Over
240 minutes 6 of the 7 misses have lines that need 23 to 232 sessions at once, past the 20 of count 8: the criterion's
reach bound does not hold the cap, so these are counted as within reach although no run of the app reaches them. With
each start drawn from the measured starts: 44 % (52 % in reach), none slower.

## Every held job against the speed-first criterion (the round's result, D77)

check-speed, 2,000 replays per job, every one of count 7's 558 held jobs, starts drawn from count 5's spread, redo q 0.096
at 0.52 of a piece, one final check c, naming 1 s a piece. "Before" is the repaired design (D68, D69) under the same drawn
starts; "after" is the speed-first design. Source: `research-tree/build/units/kit-speed/check-output-fast.txt`.

**Verdict: NOT PASSED.**
1. Never slower than stock: **PASS**, 0 of 558 slower.
2. Every job with a line above 1 reaches it: **FAIL**, 126 of 203 do and 77 do not (before 79); 0 exempt. Misses include a
   4-hour job (W 6190 s, p 37, line 7.62, W/T 6.25) and 40-minute jobs (line 2.02, W/T 1.82; line 6.62, W/T 4.66).
3. Share of the speed limit reached (reported, no threshold): median 0.76 (before 0.73), p10 0.46 (before 0.40).

| job size (minutes) | jobs | line above 1 | reach, before | reach, after | speed-up W/T mean, before | after | paid/W median, before | after |
|---|---|---|---|---|---|---|---|---|
| all | 558 | 203 | 79 | 126 | 1.59 | 1.70 | 1.00 | 1.00 |
| under 7 | 227 | 21 | 0 | 5 | 1.00 | 1.01 | 1.00 | 1.00 |
| 7 to 20 | 144 | 55 | 16 | 35 | 1.10 | 1.18 | 1.00 | 1.84 |
| 20 to 40 | 80 | 48 | 26 | 32 | 1.61 | 1.80 | 1.46 | 2.29 |
| 40 to 98 | 67 | 46 | 24 | 35 | 2.45 | 2.75 | 1.53 | 2.72 |
| 98 to 240 | 30 | 24 | 11 | 16 | 3.95 | 4.22 | 1.45 | 2.34 |
| over 240 | 10 | 9 | 2 | 3 | 9.16 | 9.35 | 1.23 | 1.48 |

Tokens are reported, not judged: paid session time over W has a maximum of 9.00 in the design.

**Each method off (400 replays a job; the design over the same replays: 0 slower, 127 reach, score 0.76).**
- Start at naming off: 83 slower, 86 reach. This is the main gain.
- Commit gate off: 8 slower, 125 reach.
- Per-piece runs off: 1 slower, 120 reach.
- Naming gate off: 42 slower, 139 reach.
- Late binding off (bound at spawn, take-back by elapsed start): 0 slower, 144 reach, so late binding costs 17 jobs.
- Residual predictor, top-up sessions, the lead's lane slot: no effect.

**Printed beside, no pass (reach, slower).**
- Starts independent: 147, 0.
- Final run in 4 shards: 130, 0 (98 to 240 minutes: 4.75 against 4.05).
- Pieces doubled (favourable bound): 152, 0, score 0.83.
- Told the true piece time: 140, 0.
- Warm pool, every start 10 % shorter: 136, 0.
- Naming at 20 s a piece: 63, 0.
- Start fixed at 208 s: 133, 51 slower.
- Work spread as counted (count 11): 122, 7 slower.

**The structural causes the run points to (none run; no repair round).**
1. Late binding is worse than the visible take-back: swap it.
2. The start itself (median 208 s, correlated within a job, only a tenth of it reading) is the cap; what a helper does
   before its first write is not counted.
3. Pieces shorter than a start: finer pieces are the largest lever beside (152); whether a lead can split finer is not
   counted.
4. With the counted work spread, 7 jobs are slower than stock: the commit gate must carry the spread.
5. The final run in shards.

## Build order (verified pieces first; each with its pass test)

1. The checked machine as the commit point and the one account (built, ALL PASS 23 cases). Pass: the build replays
   its event logs and agrees with `machine/transitions.json`; the checker stays ALL PASS.
2. The check ahead in the queue (D64, in the machine). Pass: in replayed jobs at most one check on the span.
3. The queue, its width decided online with the take-back (D68, D69), helpers above 5, the window per repository
   (D60). Pass: the repair's criterion on held-out jobs, each against its own line (D70). Not to be built as it stands:
   the run refutes it on all three lines (D68); its three repairs come first.
4. Long commands in the background (stock tool, D65). Pass: in replays the result is ready before it is needed.
5. The start (D61, measured): the fork from a lead window up to 0.1 M, else a fresh helper. Pass: whole part sooner
   than a fresh helper's and tokens per part no higher. The environment start after its own measurement.
6. Redo first, to the holding state, cascadeless (D67); its size counted (count 2b, 0.52 of a part at the upper
   figure). Pass: replays find no redo forcing another, redo under 0.52 of a part.
7. Validation by value (D63). Pass: no replayed `no` whose result differs from the serial order.
8. One hard task split by dependence (D62). Pass: landings of its groups fail no more often than list parts.

## Reading ledger

| source | read by | how |
|---|---|---|
| 05 Graham 1966 | b2b897cd | in full (OCR text) |
| 07 Heartbeat, PLDI'18 | b2b897cd; helper B | in full, pages 1-15 |
| 08 BHG chapter 1; 09 Zuul, Project Gating; 10 Luby, Sinclair, Zuckerman 1993 | helper B | in full |
| 01, 02, 03, 04, 06 | helper A | in full; A1 and A2 folded into D60 and the time model, A3 into D67, A4 into D62, D63 and below |
| 03 Karger, online algorithms; 07 Heartbeat | the first repair helper | in full (07 as text); 03's ski rental and 07's lazy splitting, promotion and work bound into D68 and D69 |
| MECHANISMS-NEURAL.md, MECHANISMS-DATA.md | b2b897cd; helper B; both repair helpers | in full; D 7.2 and D 7.3 into D70 |
| MapReduce (Dean, Ghemawat 2004); LATE (Zaharia et al. 2008); Mantri (Ananthanarayanan et al. 2010); Dolly (Ananthanarayanan et al. 2013) | speed-first helper A | in full; into D72 and D75 (copies, the start's tail, the first-landing rule) |
| 07 Heartbeat; 09 Zuul, Project Gating; Ekstazi | speed-first helper B | in full; into D72, D73 and D74 |
| MECHANISMS-NEURAL.md, MECHANISMS-DATA.md | speed-first helper C and its successor, each itself | in full, before writing D71 to D77 |

## Limits

- The medians are of one person's jobs on one PC. Another person's classes need their own count (the scripts run on
  any Claude Code history). Stock's time is the active time of his jobs under his hooks; the testing department
  measures stock as shipped.
- The redo rate counts what happened in his jobs, whose helpers mostly wrote their own files. Where parts touch shared
  code it can be higher; D60's window and D63 answer that, the rate is not assumed.
- The fork result rests on three small parts, one start per arm, one small lead window.
- Part A, A4: parts released as the plan names them would shorten F (not counted).
- 59 % of the code files of count 3 are gone from disk and counted as groups of one.
- The repair's result is a simulation on his held jobs' W, F, p and c, not a replay of the jobs. The parts of one job are
  taken as alike in time; their spread inside a job is not counted, and a spread would make the lower bound of D68 looser.
  The decisions are made once per job with no redo and replayed with it; a session deciding during redo could differ.
- The criterion's reach bound does not hold the 20-session cap, so some lines it counts as within reach need more
  sessions than the app has run at once.
- Other people's jobs are not tested; the counts and the check run on any Claude Code history.
- Speed-first round. The cap of 20 sessions at once (count 8) and the lane's 4 slots with its shard factor (r57-0159) hold
  on this machine only; another machine counts its own. The shared start factor (count 11) comes from siblings that
  probably shared a brief, so it is an upper value. D71's threshold table is computed without the in-piece test stretch.
  The work spread of alike pieces is a lognormal fitted to two quantiles of 24 groups. How two copies of one piece relate
  is not counted (no piece ran twice); copies carry no pass. How much of a start is the piece's own reading is not
  counted beyond count 12b's read calls; its least favourable split is printed beside.
