Session b2b897cd

Read `research-tree/build/KIT-ARCH-CURRENT.md` first: it says what is true now. This log is the record in time order.
Retracted statements were taken out on 2 December 2026 and are kept in `research-tree/build/RETRACTED-2026-12-02.md`;
a line in square brackets marks each place.

Cap 42 M tokens (expected about 34 M: designer 20 M, basis 8e44d724 15.8 M in KIT-DESIGN-STATE; one successor at the
window line 8 M, basis KIT-RESEARCH-STATE successor 7.8 M; the start measurement 6 M, its own approve: still needed).

## Log

- 2026-12-01: usage read (weekly all models 19 %, Fable 12 %, resets 2026-12-07). The owner answered the cap question
  "42 M (Recommended)": cap 42 M for the round.
- Read in full: the brief; KIT-DESIGN sections 1 and 7; the rejected hypothesis sections 0, 1, "Consistency" (with
  "Open between the parts"); P2-PROTOCOL.md; MECHANISMS-NEURAL.md; MECHANISMS-DATA.md; REPAIRS-MERGED sections 0, 3, 8;
  STEP1-COUNT.md; teaching material 05 (Graham 1966, whole OCR) and 07 (heartbeat, PLDI'18, pages 1-15).
- Counted from held transcripts, no run: `research-tree/build/units/kit-speed/time-split.mjs` (output
  `time-split.txt`, `time-split.json`): 1,056 typed jobs, 549 that wrote files, 4,770 helper threads. Every gap is
  given to the event that ends it. Model time is 75 to 86 % of a writing job's active time (small 86 %, 40-minute 75 %,
  4-hour 35 %); tool waits for read, search and edit are under 1 %; shell commands 11 to 19 % (4-hour 62 %, long
  commands); tests 1 to 2 %; waiting on helpers 4 %. Medians: small 212 s active, front 73 s, 2 files; 40-minute
  1,303 s, front 243 s, 7 files, tests 29 s; 4-hour 7,459 s, front 180 s, 15 files, tests 45 s (10 jobs only).
- Checkpoint at the window hook (229 K, hard line 297 K). Next: the line per class (below, computed by
  `research-tree/build/units/kit-speed/check-speed.mjs`), then the hypothesis, the page, the checks.

## The pass line per class (written before any design choice; computed, not chosen)

[A pass rule of the speed rounds stood here: a speed-up line per class of job, from the earlier picture of a job (a
front, equal file-sized parts, one check) sized on the owner's past jobs. Withdrawn: see KIT-ARCH-CURRENT.md, section 3,
items 4 and 11.]

## Check outputs

`node research-tree/build/units/kit-speed/check-speed.mjs` (full output in `units/kit-speed/check-output.txt`):
exit 0. [Simulation figures called a pass against the class lines "on measured terms" stood here. Withdrawn: see
KIT-ARCH-CURRENT.md, section 3, items 3, 4 and 11.] The machine checker re-run: ALL PASS 23 cases, 130837 states; check-hypothesis: ok.

## Hand-back

- Deliverable: `docs/program/hypotheses/KIT-SPEED-HYPOTHESIS-2026-12-01.md` (D60 to D66). Page:
  `docs/program/hypotheses/kit-speed-page.html` (local file; not yet published as an Artifact, not yet looked at in a
  screenshot: the window line came first).
- Tokens, once per message id from this session's transcript: 44 messages, 8.13 M (no helpers). Cap 42 M.
- Not done: the fork-start measurement (needs his approve:, about 6 M); the counts of redo, observed-set overlap and
  a hard task's groups (no run); the other teaching sources 01, 02, 03, 04, 06, 08, 09, 10 were not read by this
  session (window line; no decision rests on them, ledger in the hypothesis); the checking session's one review.
- Largest risk: redo. [A simulation reading against the class lines stood here. Withdrawn: see KIT-ARCH-CURRENT.md,
  section 3, items 3, 4 and 11.]

STOPPED: window line (about 295 K of a 308 K hard line) after the deliverable, the page and the checks; nothing committed.

## Message from the starting session (local_a7143a07), received after STOPPED, appended verbatim as asked

The owner's further words and six amendments to your brief, in force now; append this message to your state file.

His words, verbatim (they outrank the brief): "Before the token gap, I want you to actually properly analyze that the handoff you're gonna give it to it. It must not have the session waste time, waste tokens, waste review rounds for things that don't really matter all that much and cost us hours and hours of our time. Like it has to be fast. The speed up has to be good. Are you getting me? That's the whole point of the parallelization. Like everything, like we need to like start implementing what works, what we know that works, what's verified to work. Like this whole, it took me an entire night to just to get to this point. Okay, after all of those sessions that I had, I don't want a repeat of that."

Amendments to `research-tree/build/briefs/KIT-SPEED.md`:
1. The round's own speed counts. Do only steps whose result can change the design or the build. No part designers, no review of your own, no repair round over small faults, no script beyond `tools/check-hypothesis.mjs`; drop the brief's extra acceptance script.
2. Read only what a choice needs. For the pass line, the work-span and serial-fraction passages of the sources, not whole textbooks (section 5's "in full" is withdrawn for them). The two learning files are read once, only because the hypothesis gate requires it.
3. Build on what is known to work: Claude Code features that exist today (subagents with forked context, background agents, worktrees, prompt caching) and the last round's checked machine. Prefer these over new mechanisms; a new mechanism needs a measured or quoted reason.
4. Of the five disagreements, resolve only the two that set speed: the opening allowance against the start's first claim, and the check term against the queue. List the other three.
5. End the round with a short build order of verified pieces, each with its pass test, so implementation starts on his word. Pieces that are already checked or measured come first.
6. Show him the first page as soon as the pass line and the first mechanism exist, before anything else is checked.

## Where the amendments stand (this session, at its window line; only state-file writes pass)

1. Already met: no helpers, no part designers, no review, no repair round. `check-speed.mjs` was written and run once
   before the message; it is dropped from now on (`tools/check-hypothesis.mjs` passed on the deliverable).
2. Met: only Graham (05) and heartbeat (07) were read; the other eight sources were not.
3. Met: D61 is the stock fork subagent or a session started with context "fork"; D65 is the stock background tool;
   D64 and D66 are the last round's checked machine, unchanged. Only D63 is new (observed read and write sets as the
   overlap answer), with its quoted reason (08 through P2 D29) and no change to the machine.
4. The two that set speed are resolved (D66): the opening allowance takes P2's E = (w0 - 1)·(r_start + r0) + w0·c_call,
   so splits open at once; the check term takes P2's prefix form, one check on the span (D64). The other three, listed
   and not argued further: a clash at the head; a helper's unlanded item after a stop; the selected check, closing run
   and time clock outside the machine.
5. The build order below.
6. The page exists (`docs/program/hypotheses/kit-speed-page.html`) but is not published: this session is past its
   window line. The starting session should publish it as it is.

## Build order (verified pieces first; each with its pass test)

[This build order belongs to the earlier design (a lead hands file-sized pieces to helpers), superseded as the kit's architecture on 2 December 2026; nothing of it was built; its pass tests are tests of that design. See KIT-ARCH-CURRENT.md, section 3.]

1. The checked machine as the commit point and the one account (built, ALL PASS 23 cases). Pass: the build replays
   the machine's event logs and agrees with `machine/transitions.json` on every step; the checker stays ALL PASS.
2. The check ahead in the queue (in the machine, D21/D64). Pass: in replayed jobs at most one check stands on the span.
3. The width rule at the lead's first write, P = min(files, W/S), no split below 2 (D60; terms measured). [A pass test
   against the class line stood here. Withdrawn: see KIT-ARCH-CURRENT.md, section 3, items 4 and 11.]
4. Long commands in the background (stock tool, D65). Pass: in replays the result is ready before the session needs it
   in most cases.
5. The forked start (stock feature, D61), after his approve: of the one measurement (about 6 M). Pass: start below the
   fresh 210 s, and paid tokens at most twice stock's.
6. No-test codebases in parallel by observed read and write sets (D63), after the overlap count. Pass: no replayed pair
   whose sets did not meet gives a result different from both serial orders.
7. One hard task split by the code's dependence (D62), after the count of groups. Pass: held hard tasks fall into at
   least P groups.

STOPPED (unchanged): window line; nothing committed.

## Correction from the starting session (local_a7143a07), appended verbatim as asked

Correction to my last message: it cut substance along with procedure; the owner says so. Section 7 of `research-tree/build/briefs/KIT-SPEED.md` now holds his words and the correction; append this to your state file.

His words, verbatim (they outrank my last message): "Now I think you took my advice too literally and try to fit between the confines of my argument and watered down the actual plan we had, which may lead to us getting a weaker piece of architecture design."

In force now:
- Kept, procedure only: no review of your own, no repair round over small faults, no extra acceptance script, no re-check of unchanged work; the first page early; the end includes a build order of verified pieces, the checked or measured ones first.
- Withdrawn, amendment 2: you read the parallel-processing and algorithm-analysis material in full, as his order of 1 December and rule 9 require; helpers may read other sources in parallel for facts.
- Withdrawn, amendment 3: mechanisms are the strongest form the research supports, new or existing. Claude Code's present features are options weighed like any other, never a ceiling. "Verified to work" governs the build order, not what the design may consider.
- Withdrawn, amendment 4: resolve all five disagreements.
- Withdrawn, "no part designers": parallel part designers for independent parts are allowed, with the frame first, and part files kept small so that no window line breaks a part.

## What the correction leaves for a successor (this session is past its window line)

- Done: D60 to D66 [a statement that the pass line per class stands was here; withdrawn: see KIT-ARCH-CURRENT.md,
  section 3, items 4 and 11]; all five disagreements are resolved in D66 on the
  machine's side (none was dropped), so the withdrawal of amendment 4 needs no change. The build order above stands.
- Not done, and owed under the correction: the full reading of the parallel-processing and algorithm-analysis material
  not yet read by this session: 01 greedy, 02 approximation (load balancing), 03 online algorithms, 04 Sgall's
  on-line scheduling survey, 06 Schwiegelshohn's scheduling course; and 08 (BHG chapter 1), 09 (Zuul), 10 (Luby) that
  D63, D64 and the redo risk lean on through P2. Sources:
  C:\Users\User\Documents\projects\research-runs\kit-algorithm-2026-12-01\text\ (the .sq.txt forms are smallest).
- What that reading can change, so the successor reads with these questions: whether non-clairvoyant on-line bounds
  (03, 04) lower the line for jobs whose part sizes are unknown at the split (D60 assumes equal parts); whether LPT or
  another list order (02, 06) shortens the span over equal groups; whether Luby's restarts (10) bound the redo risk that
  breaks every list class under one redo; whether a stronger start than the stock fork (D61) follows from 07's
  promotion of the oldest frame; and whether 08 gives a cheaper validation than observed sets for D63.
- Each answer that changes a choice goes in as a new decision block or a revised one; `tools/check-hypothesis.mjs`
  must pass; the page is republished with the new figures.

## The owner's approve: of the fork-start measurement

- 2026-12-01, the owner, in this session, to the question "approve: measure the forked helper start (about 6 M
  tokens)?", answered verbatim: "Approve". Taken as his approve: for the measurement named in the hypothesis's section
  "The measurement that needs his word": three past list jobs of this repository, in a copy of the repository, the same
  parts started once as fresh helpers and once as forked helpers (Sonnet, 6 starts each), time and tokens to the first
  write recorded per start; tau = (fresh - forked) per start, heartbeat's protocol (07 p9). About 6 M tokens, inside the
  round's cap of 42 M (8.13 M spent by this session).
- Not run here: this session is past its window line and only state-file writes pass. It runs in a fresh session,
  started by the starting session (local_a7143a07), with a fresh usage reading and a token limit line per helper
  (harness-kit/ORCHESTRATION.md section 3). Its result decides D61 and the build order's piece 5.

## The measurement session

- 2026-12-01, the owner, verbatim in part: "Okay, yeah, I give approval to start a new session ... make all the
  measurements that could even be remotely relevant to this" (in full in `research-tree/build/briefs/KIT-SPEED-MEASURE.md`
  section 1). Usage read before the start: weekly all models 20 %, Fable 12 %.
- Started session local_f6f6590d (kit-speed-measure; kind run, Sonnet; shares this checkout) from that brief: the
  approved fork-start run (at most 6 M) and ten counts from held transcripts; limit 12 M (expected about 9 M). Round so
  far: this session 8.13 M at the last count, plus this turn; the round's cap 42 M.
- Not done for the flags he named: no app file, flag or setting is edited for the measurement (it needs a handful of
  starts, far below the 20 limit, and the session-level fork exists). Recorded as a build option with his word then.

## The round's tokens after the fork-start run (starting session local_a7143a07, 2026-12-01 08:3x UTC)

- Usage read: weekly all models 22 %, Fable 13 %, resets 2026-12-07 12:00 UTC.
- Tokens, once per message id from the transcripts: this designer session 15.07 M (71 calls; 8.13 M at its hand-back,
  the rest relays at its window line); the measurement session and its six starts 22.8 M (its state file; 3.8 M past
  its 19 M limit); the starting session since 00:20 UTC 8.51 M (35 calls). The round: about 37.9 M without the
  starting session, about 46.4 M with it, against the cap of 42 M. Nothing more is started until the owner gives a cap.
- Owed (section "What the correction leaves for a successor", plus the measurements): the full reading of 01, 02, 03,
  04, 06, 08, 09, 10; redo (MEASUREMENTS.md count 2; [a reading against the class lines withdrawn: see
KIT-ARCH-CURRENT.md, section 3, items 3, 4 and 11]); D63's rule that
  a command running code reads the whole tree (83 % of pairs meet, count 1); the fork result folded into D61 and build
  piece 5 (MEASUREMENTS.md section 6); the lines from count 7; the page republished. Expected about 14 M in two
  parallel designers (one reads 01 to 06 without 05, one reads 07 to 10 and owns the hypothesis) and the starting
  session; per-session limits 6 M, 11 M and 3 M; cap asked 21 M.

## The revision (the owner's "Yes, revise it" and cap: of 21 M, 2026-12-01)

- Session 470516f5 (this designer session after its resume; b2b897cd's messages are inside its transcript, counted
  once per message id). The owner, in this session, to "Revise the speed design with the redo and fork results?":
  "Yes, revise it". To "cap: tokens for revising the speed design? ... Expected about 14 M": "21 M (Recommended)".
- Meter read before the starts: weekly all models 22 %, Fable 13 %, resets 2026-12-07 12:00 UTC; this window 115 K.
- Spent by this session at the answer, once per message id (b2b897cd and 470516f5 together): 16.4 M. The cap line
  below is that plus the owner's 21 M, so the fan-out gate keeps the revision inside his 21 M.
- Plan: two Opus analyse helpers in parallel, each reading its half of the material in full itself (rule 9; part
  designers allowed by the correction above): A reads 01, 02, 03, 04, 06 and writes its decision blocks to
  `research-tree/build/units/kit-speed/revise/PART-A.md` (brief `briefs/KIT-SPEED-REVISE-A.md`, limit 8 M, expected
  about 6 M); B reads 07, 08, 09, 10 and the measurements, owns the hypothesis, check-speed and the page (brief
  `briefs/KIT-SPEED-REVISE-B.md`, limit 10 M, expected about 8 M); B then folds PART-A in. Basis hc1-0110 (analyse
  on Opus, median 8.1 M per helper, 19 helpers). This session coordinates, about 3 M, and publishes the page.

Cap 37.4 M tokens

## The revision's result (2026-12-01)

- Part A (scheduling, 01 to 06 read in full): `research-tree/build/units/kit-speed/revise/PART-A.md` and its simulation
  `revise/partA3.mjs`. Part B (07 to 10 read in full) revised the hypothesis (D60 to D63, D65, new D67 on redo),
  `check-speed.mjs` (expected redo and the measured 208 s start in the model) and the page, and folded part A in. The
  starting session's correction (the start stays at the measured 208 s; the fork enters only through shorter parts) was
  passed to part B before its fold.
- The machine checker's 23 cases pass; check-hypothesis ok. [The simulation's verdicts per class against the class
  lines stood here. Withdrawn: see KIT-ARCH-CURRENT.md, section 3, items 3, 4 and 11.]
- The count named next: a redo's time against the part's first run, from
  count 2's redone helpers in held transcripts (no run). Not started: waits for the owner's word.
- Page published (private): https://claude.ai/artifact/X529rPadeD5PEq4FaKPvPw
- Tokens, once per message id, this session with its two helpers: 28.27 M at this record, so the revision spent about
  11.9 M of the owner's 21 M. Nothing committed.

## Count 2b and the update (the owner's "Yes, count it", 2026-12-01)

- The owner, to "Count how long a redo takes from the past records?": "Yes, count it". Done here, no helper, no run:
  `units/kit-speed/measure/count2b-redo-size.mjs`, MEASUREMENTS.md section "Count 2b". A redo from the holding state
  takes 0.52 of the first run on average (upper figure, used), 0.22 weighted by shared files.
- check-speed now reads rho from count 2b. [The simulation's verdicts per class against the class lines stood here.
  Withdrawn: see KIT-ARCH-CURRENT.md, section 3, items 3, 4 and 11.] Hypothesis and page updated; page republished
  (version 2).
- After the update: the machine checker's 23 cases pass; check-hypothesis ok. Tokens, once per message id,
  this session with its helpers: 33.64 M, so the revision and count 2b spent about 17.2 M of the owner's 21 M. Nothing
  committed.

## Every held job, not the class medians (the owner asked whether the algorithm is general, 2026-12-01)

- An estimate from a simulation over the sizes of the owner's past jobs, not a test:
  `units/kit-speed/per-job.mjs` (check-speed's simulation, 2,000 runs per job) on count 7's 558 writing jobs, each
  against its own pass line from its own W, F, p, c: `per-job.json`. 203 jobs are split. Of those, 33 % reach their
  own line (median gain 1.70, median line 1.70); by size 34 % (5-12.6 min), 45 % (12.6-40), 30 % (40-98), 29 % (98-240),
  0 % (over 240). 13 short jobs (under 5 min) are split and come out slightly slower than stock (median 0.96): the
  width rule picks P from the line and does not weigh the start. The class-median verdict ("40-minute passes") does
  not hold job by job; it is a property of the median job. Not tested: other people's jobs.

## The repair (the owner's "Yes, repair it" and cap: of 12 M, 2026-12-01)

- The owner, to "Repair the design at these two causes?": "Yes, repair it". To "cap: tokens for the repair? ...
  Expected about 10 M": "12 M (Recommended)". Meter: weekly all models 23 %, Fable 13 %; this window 258 K.
- Spent by this session with its helpers at the answer: 36.44 M. The cap line below is that plus his 12 M.
- One Opus analyse helper (brief `briefs/KIT-SPEED-REPAIR.md`, limit 10 M, expected about 8 M, basis hc1-0110);
  this session coordinates, about 2 M.

Cap 48.4 M tokens

## The repair's pass criterion (fixed by the repair helper on 2026-12-01 before the repaired model was run; not to be changed after)

[The repair round's pass criterion stood here (not slower than stock on any job, a token line, every job within reach
to reach its class line), the designer's own strictness. Withdrawn: see KIT-ARCH-CURRENT.md, section 3, item 11.]

## The repair's result (2026-12-01, the second repair helper, from the first's checkpoint)

- Built per `units/kit-speed/repair/CHECKPOINT.md`: `units/kit-speed/check-speed.mjs` now judges every held job (the old
  width rule kept as "before"; D68's online rule and D69's take-back as "after"; two variants with no pass), writes
  `per-job-repair.json`; `per-job.json` kept as the before record. Run once (`check-output.txt`); the before figures
  reproduce the earlier per-job run (33 %, 14 slower).
- An estimate from the simulation over the sizes of the owner's past jobs, not a test. Per job, of the 203 with a
  line above 1 (170 within reach): reaching the line 33 % before, 47 % after (56 % of those in
  reach; 85 % told the true part time); faster than stock 189 and 191 of 558; slower 14 and 1 (553 s, by 0.1 %); over 2 W
  10 and 40. By size after: 0, 29, 65, 67, 67, 22 % (before 0, 47, 42, 30, 29, 0 %). [A reading that the class medians meet their lines, and a verdict against the fixed
  criterion, stood here. Withdrawn: see KIT-ARCH-CURRENT.md, section 3, items 3, 4 and 11.]
- Causes and the structural repair each points to are in
  D68's Refuted if (token line inside the rule; redo term at its upper value; a part-time estimate better than the lower
  bound). None was run: no repair round, per the brief. The reach bound does not hold the 20-session cap (Limits).
- Hypothesis D68 to D70, the criterion copied, the per-job section; page redrawn (share reaching the line by size).

## The repair's close (designer session 470516f5, 2026-12-01)

- Two helpers: the first stopped at its window line with the design and plan in `units/kit-speed/repair/CHECKPOINT.md`;
  the successor built it (D68 to D70), ran the simulation once and wrote the hypothesis and page. An estimate from
  the simulation over the sizes of the owner's past jobs, not a test: 1 job of 558 slower by 0.1 %; 40 jobs over 2 W;
  74 of 170 jobs within reach short of their line; split jobs reaching their line 33 % to 47 %; slower than stock 14
  to 1. [A verdict against the fixed criterion stood here. Withdrawn: see KIT-ARCH-CURRENT.md, section 3, items 3 and
  11.] Three structural fixes named, none run: the token line inside the rule, a part-time
  estimate from what a part reads (a count first), a margin for near ties.
- Page republished (version 3). Tokens, once per message id, this session with its helpers: 46.02 M, so the repair
  spent about 9.6 M of the owner's 12 M. This session's window is near its line (about 295 K): further work goes to a
  fresh session from this file. Nothing committed.

## The speed-first round (the owner, 2026-12-01, 12:2x UTC; designer session 470516f5)

- The owner, verbatim, after the repair's close: "I think we should ignore the token cost, do proper performance
  engineering here, maximizing as much throughput and speed as possible, and using various methods, algorithms, all of
  that shit, all of that stuff, etc., etc. And we'll look at how to decrease token usage after where we have a very
  good, we have the amazing results on throughput and speed, etc., etc."
- Told what was understood and intended (r57-0018): tokens counted and shown, not judged; [pass rules told here
  withdrawn: see KIT-ARCH-CURRENT.md, section 3, item 11]; five method families from the record, papers
  held here, no download (one helper per piece from the start; pieces handed out as the lead names them; backup copies
  of slow or late pieces, first finished wins; each piece tested as it lands and the final test split; idle sessions
  take unstarted work). To "cap: ... Expected about 14 M": "25 M". Meter: weekly all models 23 %, Fable 13 %.
- Spent by this session with its helpers at the answer (once per message id): 48.21 M. The cap line is that plus 25 M.
- Plan: two Opus analyse designers side by side (A: stragglers, backup copies, the start's tail; B: the critical path,
  hand-out during the front, per-piece tests, the final test, taking unstarted work), each writing decision blocks and a
  simulation spec into its own file; then one Opus builder folds both into the hypothesis, `check-speed.mjs` and the page,
  runs the check once. Briefs `briefs/KIT-SPEED-FAST-A.md`, `-B.md`, `-C.md`.

Cap 73.2 M tokens

## The speed-first pass criterion (fixed by the designer session on 2026-12-01 before any design of this round; not to be changed after)

[The speed-first round's pass criterion stood here (never slower than stock on any job, every job to reach its class
line, a share of each job's speed limit as the score), the designer's own strictness on the earlier picture of a job.
Withdrawn: see KIT-ARCH-CURRENT.md, section 3, items 4 and 11.]

## The speed-first round's result (2026-12-01, designer session 470516f5)

- Helpers: A (stragglers, `units/kit-speed/fast/A-TAIL.md`), count 11 (starts of siblings spawned together: ICC of log
  start 0.94, 0.87 to 0.97, 36 groups, 138 helpers, an upper bound; work spread p10 0.82, p90 1.19), B (critical path,
  `fast/B-PATH.md`; count 12: naming spread median 26 s, reading 10 % of a start, one full suite run median 7.7 s against
  c 20.6 s), C (built check-speed for D71 to D77, stopped at its window line: `fast/C-CHECKPOINT.md`), C's successor (the
  hypothesis: criterion copied, D71 to D77; check-hypothesis ok). One full simulation run, `units/kit-speed/check-output-fast.txt`,
  `per-job-fast.json` (2,000 replays a job, 522 s).
- An estimate from that simulation over the sizes of the owner's past jobs, not a test. [Pass and fail verdicts
  against the fixed criterion stood here. Withdrawn: see KIT-ARCH-CURRENT.md, section 3, items 3 and 11.] 0 of 558
  slower than stock; 126 of 203 jobs with a line above 1 reach it (before, the repaired design under the same drawn
  starts: 79), 0 exempt. Share of the speed limit reached, median 0.76, p10 0.46 (before 0.73, 0.40). Speed-up W/T mean 1.70 (before 1.59); by size
  1.01, 1.18, 1.80, 2.75, 4.22, 9.35 (before 1.00, 1.10, 1.61, 2.45, 3.95, 9.16). Tokens, paid session time over W,
  median by size 1.00, 1.84, 2.29, 2.72, 2.34, 1.48 (max 9.0); reported, not judged.
- What each method buys in the same simulation, an estimate (method off, 400 replays a job, against the design's 127 reaching and 0 slower): start at
  naming off: 83 slower, 86 reach (the main gain); commit gate off: 8 slower; per-piece runs off: 120 reach; naming gate
  off: 42 slower, 139 reach; late binding off (bound at spawn, take-back by elapsed start, visible to a session): 0
  slower, 144 reach, so late binding costs 17 jobs; the residual predictor, top-up sessions and the lead's lane slot:
  no effect. Beside, no pass: starts independent 147; final run in 4 shards 130 (98-240 min 4.75 against 4.05); pieces
  doubled 152, score 0.83; told the true piece time 140; naming at 20 s a piece 63; start fixed at 208 s 51 slower;
  work spread as counted (count 11): 7 slower.
- The structural causes the simulation run points to, none run (no repair round, per the briefs): (1) late binding is worse than
  the visible take-back: swap it; (2) [a statement that a helper's start is the cap stood here; withdrawn: see
  KIT-ARCH-CURRENT.md, section 3, item 1]; (3) pieces shorter than a start:
  finer pieces are the largest lever beside (152), uncounted whether a lead can split finer; (4) with the counted work
  spread 7 jobs are slower than stock: the commit gate must carry the spread; (5) the final run in shards.
- Spent by this session with its helpers: 67.54 M of the 73.2 M line before the result section and page.
- Close (designer session 470516f5): the hypothesis holds D71 to D77, the criterion and the result section (check-hypothesis
  ok, written by a Sonnet helper after reading both learning files in full); page republished as version 4 (speed-up
  over stock by job length, before and after; what each method buys; the next fixes). Tokens, this session with its
  helpers, once per message id: see the count below. Nothing committed.
  Count at the close: 68.61 M, so the round spent about 20.4 M of the owner's 25 M.

## The start round (the owner, 2026-12-01 evening; designer session 470516f5, now on Fable)

- The owner, verbatim, after the speed-first result: "The helper startup is our real limit, as you're saying, like
  that's the bottleneck. Otherwise, everything else is super fast. First of all, be sure that this statement is actually
  accurate to what is actually going on, okay? Secondly, then focus on how to work around and how to fix that limit. We
  can't just accept it as it is. Understood? And also, I was also thinking that from I previously researched that this
  harness kit parallelization maximization parallel performance engineering has been already done and published for
  genetic engineering. So uh, we could research, find them, download their repos, and actually compare their work with
  ours and see where theirs is better than ours, and actually adopt the better ideas from there. We could do that. So,
  like, take a look into that as well."
- Told before any work (r57-0018), from the record: count 5's "start" is a helper's first event to its first write,
  a median 17 calls, only a tenth of it in Read calls (count 12b), so it is model turns before a first write, not a
  launch; and count 7's W already adds each helper's whole active time, so the simulation's start on top of a piece's
  time may count part of it twice (D69 named this). To "cap: ... Expected about 33 M": "40 M (Recommended)". To "fact:
  ... Did you mean agentic engineering ...?" (options: agentic engineering; genetics pipelines): "both of them".
  Meter: weekly all models 24 %, Fable 13 %.
- Spent by this session with its helpers at the answer (once per message id): 69.97 M. The cap line is that plus 40 M.
- Plan. Wave 1, side by side: V1 (Sonnet build) the simulation with each cost off in turn; V2 (Sonnet build) count 13,
  what a helper's time to its first write is made of, and the lead's own counterpart; P1 to P3 (Sonnet collect)
  published work: papers on running model agents in parallel, open-source tools that run coding agents side by side,
  genetics workflow engines. Then: the repos named with source and size for his approve: before any download; the
  designer reads V1, V2 and the material itself and designs the fix; one simulation; the page.
  Briefs `briefs/KIT-START-*.md`. No download in wave 1.

Cap 110.0 M tokens

## The start round: the verdict on "helper start-up is the limit" (2026-12-01, designer session 470516f5)

- **Not accurate, on two grounds.** (1) Count 13 (MEASUREMENTS.md): the launch is a median 3.8 s (n 1,130); count 5's
  208 s is first event to first write over a median 13 model turns and 17 calls, 78 % of it model time; the typical
  helper writes one file, 65 % of the way through its life; the writing turn is a median 34 s and 5,686 output tokens;
  a lead with no helper reaches its first write in 92 s over 4 calls; a thread at work reaches its next new file in 60 s
  (main) or 44 s (helper). So the 208 s is the task's own work, and count 7's W already holds it. (2) The sensitivity
  run (`units/kit-speed/check-output-sens.txt`, mode KIT_SPEED_SENS=1, 400 replays a job): with every start 0, halved
  or fixed at 30 s the design is unchanged (reach 127, score 0.76, mean W/T 1.70). The start does not bind even inside
  the simulation. The designer's statement to the owner after the speed-first run ("a helper's start-up is the real
  limit") was wrong.
- [A ceiling of the earlier picture of a job, given as what binds, with simulation figures, stood here. Withdrawn: see
  KIT-ARCH-CURRENT.md, section 3, items 3 and 4.]
- **Prior work, first search** (`units/kit-speed/prior/P1.md`, `P2.md`, `P3.md`; all from summaries; no download): three
  scheduling ideas (a helper kept for several pieces; short pieces grouped; pieces started before the plan is done).
  The owner: "y r we downloading repos?" (answer: none downloaded; not needed for these), then "okok but these three
  arent a good enough breakthrough search more or see whether getting the repos and the implementation would give give
  a breakthrough in our results and reducing complexity", then "not just that aim for breakthroughs".
- **Wave 2, started 18:4x local**: V3 (Sonnet build) count 14, where a whole job's time goes by class of turn, with the
  ceiling of each way to speed the work; S1, S2 (Sonnet collect) published ways to remove model turns and to shorten a
  turn or a write (`briefs/KIT-START-V3.md`, `KIT-START-S.md`). [A direction for the design that rested on
  look-up turns as the lever and on the earlier ceiling stood here. Withdrawn: see KIT-ARCH-CURRENT.md, section 3,
  items 2 and 4.] Spent at the start of wave 2: 77.5 M of the 110.0 M line.

## The start round: where a job's time goes, and what the ceiling is made of (2026-12-01, designer session 470516f5)

- Count 14 (MEASUREMENTS.md; 564 jobs, 327 hours): share of a job's time by class of turn, pooled: look 11 %, write
  20 %, run 25 %, hand 8 %, talk 8 %, other 28 % (unsplit); model time 69 %, tool time 31 %; calls over 60 s 22 %.
  Look-up runs sent as one turn would remove at most 1.7 %; look before the first write is 1.7 %. So the designer's
  direction after the verdict ("no look-up turns") has a ceiling of about a ninth of a job's time: withdrawn as the
  main lever.
- [Ceiling and speed figures from `units/kit-speed/start/ceiling.mjs` stood here (arithmetic in the earlier picture
  of a job, sized on the owner's past jobs), with the reading that the ceiling is the job's shape. Withdrawn: see
  KIT-ARCH-CURRENT.md, section 3, item 4.]
- Second search (`prior/S1.md`, `S2.md`, read in full by the designer; mostly from summaries): fewer turns (a separate
  searcher with 8 look-ups a turn; one script for many calls; repository maps; skeleton first, files in parallel; forks
  on one cached prefix) and faster turns (speculative edits and predicted outputs need the model server: closed to a
  kit; fast output mode up to 2.5 times output speed, not time to first token; effort; changing speed, effort or model
  in a session loses the cache); these are page summaries by a small model, leads only. Repositories: no download.
  [A judgment that no repository holds a breakthrough stood here. Withdrawn: see KIT-ARCH-CURRENT.md, section 3,
  item 6.]
- Wave 3, started 18:5x local: V4 (Sonnet build) count 15: the front by class, `other` split, long commands, the join
  after a helper, pieces inside a job (`briefs/KIT-START-V4.md`). Spent 83.45 M of the 110.0 M line.

## The start round: count 15 and the ceiling of each lever (2026-12-01, designer session 470516f5)

- Count 15 (MEASUREMENTS.md): the front is a median 126 s, 3 turns and 12 K output tokens, 84 % model time; by class
  other 36 %, run 28 %, talk 15 %, hand 12 %, look 10 %; a helper ran before the lead's first write in 10.5 % of jobs.
  `other` is shell that writes a file 10.2 % of W and plain shell 10.7 %. Calls over 60 s: 15.8 % of W is a thread
  waiting on one command alone (25 % in jobs over 98 minutes); scripts and model runs 9.4 %, wait loops 4.9 %. After a
  foreground helper returns the lead's next message comes at 83 s median with 3.9 s of model time (the batch waits for
  its slowest member). The largest piece is 2.1 times the mean piece and holds 21 % of the work after the front
  (pooled; 71 % under 7 minutes, 5.7 % over 240). One-file jobs: 191 of 564, 13.9 % of hours.
- [The ladder of ceilings from `units/kit-speed/start/ceiling.txt`, second table, with its fast-output rows, stood
  here. Withdrawn: see KIT-ARCH-CURRENT.md, section 3, item 4.]
- The direction, to be written as decisions before any run: (1) pieces handed out in the lead's first turn, the front
  beside them; (2) pieces finer than a file, the least certain (78.6 % of files are written once, so half a file is a
  split of the work before the write, not of the file); (3) [fast output as a lever stood here; withdrawn: fast
  output is out, see KIT-ARCH-CURRENT.md, section 3, item 4]; (4) drop what the method-off rows of the simulation (an
  estimate over the owner's past job sizes) showed as no effect (the residual predictor, top-up sessions, the lead's
  lane slot) and late binding (17 jobs worse in that simulation). Long waits are inside a
  piece and carry no multiplier of their own beside the split.
- Repositories: none downloaded. Page republished (version 5): the ladder of ceilings and where a job's time goes.
- Next, on the owner's word: the decisions written into the hypothesis, then a small real run (stock against the three
  changes on a few past jobs), named with its sessions and tokens for approve: and cap:.
  [This plan was overtaken: no real run was made; the owner ruled that testing comes later and is not this work's job, and that nothing more is counted from his past jobs. See KIT-ARCH-CURRENT.md, section 4.]

## The owner on the ceiling, the testing and the research (2026-12-01, after the page's version 5; verbatim)

"We're not considering the fast output case. Ideally, the fast output will be turned off mostly. We're assuming that
for our experiment. Also, I'm wondering how, if we build nothing and we're just designing shit, how the fuck are you
testing stuff? It's very confusing. How are you testing shit straight in the air? You just told me nothing has been
built yet. And also, I get that, okay, as the design gets simpler, would you say the design we've built is better than
everything else that has been pushed out on the internet, or not pushed out, or just exclaimed or claimed or like
published? Is it better than everything else? Because we need some sort of breakthrough, because at a certain point
we're gonna reach structural architectural limit to our problems, where the ceiling isn't the problem's nature itself,
and it's the architecture and the design or system dynamic we've built for the system, for the problem in solving it.
Okay, so that's where I'm trying to get at. And let me know when the design is done, it's finished. We'll get on to
testing it properly later. We just have to be confident enough that that there is ample justification for the
hypothesis we've made, and it is expected to generate a breakthrough. Also, the fact that we had discussed the
involvement of AI, LLMs, or graphs, or deep learning, or all of that stuff, and the genetic repos, the genetic stuff as
well. I'm not sure if you looked into that properly or not. I do think you've missed out on a lot of stuff that you had
to go through and research. But yeah. Do you get the point or not? First answer this."

- What follows from it for whoever continues: fast output is out of every figure [the ladder of ceilings without it
  stood here; withdrawn: see KIT-ARCH-CURRENT.md, section 3, item 4]. Nothing
  real has been run in this track except the fork-start measurement: every "pass" or "result" so far is a simulation
  over the sizes of past jobs or a count of past transcripts, and is to be called an estimate. The design is not
  claimed better than published work: unbuilt [; a statement that it is of the same family as published systems
  stood here, withdrawn: see KIT-ARCH-CURRENT.md, section 3, item 5]. The ceiling of the earlier estimates [figure
  taken out: item 4] belongs to the architecture (a lead that starts alone, one piece per written file, one flat layer of at most
  20 helpers), not to the problem. The searches of this round were two quick passes by Sonnet helpers, mostly from page
  summaries; no source was read in full by the designer; graphs, learned models and the code's own dependency
  structure were not brought in. Owed: the material read in full by the designing session, the candidate
  architectures side by side with what caps each, one chosen by reasoning, written as a finished hypothesis with its
  justification and what refutes it; then he is told it is done. Testing comes later, on his word.
- Spent 88.5 M of the 110.0 M line; the deeper round needs his go and a new cap.

## The owner's go for the research and architecture round (2026-12-01, late evening; verbatim)

"Using in mechanism, it's the same as Claude Code or Cursor. So all of what we're doing is pointless in the end since
we're already using Claude Code, which does not make sense to me at all. Absolutely no sense at all. What the fuck are
you talking about? Like I don't see this level of implementation in Claude Code or Cursor. Correct me if I'm wrong, but
I think you're still not being clear, and you have certain assumptions that you're treating as facts, which are
absolutely wrong. Not just these, there might be others as well. So you need to like look into your and self-reflect
and introspect a bit more. And also, I'd like to tell you when you're researching and all of that stuff like that,
you're doing all of it. Uh, do can make sure that you don't need a single architecture that does absolutely everything,
because every field, everything has its trade-offs. So what we usually do is build pipelines where different
architectures, different nodes in the pipeline make up for each other's trade-offs, such that if something struggles
with one specific thing, another node behind it will fix that before it reaches that node. This is just one example.
You have to learn it from the research and learning material and all of the genetics or chemist or whatever the fuck.
Okay, genetic workflow engines or whatever. Okay, all of that. So yeah, like don't read genetic as agentic. As I
previously corrected you before, uh, I wanted you to look into both of them, not just one. Okay, go for it."

- Corrected to him: Claude Code and Cursor give the parts (start a helper, background, a team, a script of helpers);
  they leave every decision to the model at the moment (whether to split, into what, in what order, a slow helper,
  when to take work in, how to check). The decision layer is the kit's. "Same as Cursor" was said from a summary of two
  blog posts.

## Assumptions of the earlier rounds that are not facts (the designer's own list, 2026-12-01; none may be inherited)

1. A job is a front, then equal pieces, one per written file, then one check. This is the estimates' model of a job,
   chosen by the designer. Every ceiling so far (3.08 and the ladder) is a property of this model.
2. Stock is one session doing all the work one thing after another, taking the sum of every thread's active time (W).
   This baseline is constructed. His real jobs already used helpers; no job was run as one session to compare.
3. His past jobs stand for the jobs a kit will meet. They are one person's, on one machine, heavy in research,
   long scripts and model runs (a quarter of the time in jobs over 98 minutes is a thread waiting on one command).
4. A piece's work cannot be divided, and a piece is a file. Neither was counted; "pieces twice as fine" is arithmetic.
5. Redo is a file edited again by another thread (9.6 %), at 0.52 of a piece: both are proxies.
6. "Never slower than stock on every single job, to the second" as the pass rule: the designer set its strictness; the
   gates it forced cost speed in the estimates (naming at once: 42 jobs a few seconds slower, 12 more reaching).
7. What published systems do and cannot do: taken from a small model's summaries of pages, some unverifiable; no paper,
   documentation set or source file was read in full by the designer. "No breakthrough in the repositories" and "of
   the same family as Claude Code and Cursor" were conclusions drawn from those summaries.
8. The limit of 20 helpers at once is the platform's limit for every form (helpers; sessions, teams and workflow
   scripts have other limits, not looked at).
9. Speed comes from scheduling helpers at all: the whole frame was taken from the first round and never set beside
   another architecture.
10. Corrected already: a helper's start-up as overhead (it is the task's own work; launch 3.8 s); look-up turns as the
    bottleneck (11 % of a job's time).
- For the round that follows: [a reading of the fields he named as the genetics and chemistry workflow engines and
  the AI agent systems stood here; withdrawn: the fields are genetics and chemistry themselves, see
  KIT-ARCH-CURRENT.md, section 3, item 7] with graphs, language models and learned models as possible nodes; the design is a pipeline of
  different nodes that cover each other's weaknesses, not one architecture that does everything; fast output is out.

## The research and architecture round (Session 470516f5 as top session, on Fable; 2026-12-01 late evening)

- To "cap: tokens for the full research and the pipeline design? Three sessions each read one field in full (genetics
  and chemistry workflow engines; AI agent systems; code graphs and learned models), then one session designs the
  pipeline. Expected about 78 M": "90 M (Recommended)". Meter: weekly all models 26 %, Fable 15 %.
- Spent by this session with its helpers at the answer (once per message id): 91.04 M. The cap line is that plus 90 M.
- Plan: three Opus field sessions side by side, each reading its field in full itself and writing
  `units/kit-speed/arch/LANE-A.md` (workflow engines of genetics and chemistry), `LANE-B.md` (AI agent systems as
  built), `LANE-C.md` (code structure, graphs, learned models, planning); then one Opus design session D writes
  `docs/program/hypotheses/KIT-ARCHITECTURE-HYPOTHESIS-2026-12-02.md` (a pipeline of nodes that cover each other;
  candidate architectures side by side; one chosen by reasoning) and a diagram. Briefs `briefs/KIT-ARCH-COMMON.md`,
  `KIT-ARCH-LANE-A.md`, `-B.md`, `-C.md`, `KIT-ARCH-DESIGN.md`. Limits 20 M each (expected 18 M, basis hc1-0110); the
  top session about 6 M. Texts fetched for reading go under
  `C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\` with a manifest: paper and documentation
  texts and single source files only; no clone, no install, nothing run. No simulation, run or build in this round.
- The top session starts D when A, B and C have handed back, checks D's files, publishes the owner's view and tells
  him the design is done. A field session that reaches its window writes a state file; the top session starts its
  successor.

Cap 181.0 M tokens

## The owner's warning on papers, and the correction (2026-12-01, minutes after the field sessions started)

- The owner, verbatim: "Hey, I don't know if you recall, but I do remember that we once did figure out that pure
  research papers did not really help us in engineering architectures that give us achieving breakthroughs. But I think
  you're going into that failure mode once more. So look at it."
- Looked at: `docs/program/RESEARCH-METHOD-RULES-2026-11-25.md` and
  `research-tree/build/improve/WHY-RESEARCH-FAILED-2026-11-25.md`. The round as briefed repeated two of its causes: the
  reading lists leaned on papers and the field files were asked for source by source (a catalogue); and the three
  readers and the deciding session were different heads. Corrected: common brief section 6 (teaching material first
  and mainly, papers only for a method and the minority; the file leads with the field's principles and limits; the
  teaching texts kept for the design session), brief D's addition (D reads the teaching material itself, end to end),
  and one message to each running field session (kit-arch-a, -b, -c) pointing at both.

## The field sessions' first hand-backs and their successors (2026-12-01, about 14:30 UTC; top session 470516f5)

- A (`arch/LANE-A.md`, 47 KB; session 55c9453a, 11.20 M): complete; 9 principles lead; 17 teaching sources read end to
  end or by whole section, 2 papers for method only. Left unread, optional: pilots, late binding and warm workers
  that keep state (the concepts documents of the task servers); no successor: session D reads that question itself.
- B (`arch/LANE-B.md`, 52 KB; session 9f30feb8, 14.10 M): reshaped on the correction; 11 principles, the table of who
  decides what across 13 systems, 8 candidate nodes; 24 builder and product texts read, 0 papers opened. At its window.
  Remaining per `arch/LANE-B-STATE.md`: the open systems' design documents; the systems that search or learn the
  pipeline. Successor started: kit-arch-b2 (local_9fa305da), limit 10 M.
- C (`arch/LANE-C.md`, 44 KB; session d443f5ba, 10.17 M): 13 principles, the table of who supplies each kind of
  knowledge and who catches its error; by its own account papers lead its reading (7 opened, no outside teaching
  source). At its window. Successor started: kit-arch-c2 (local_a94e02ab), limit 12 M: teaching material end to end,
  then the principles corrected from it (`arch/LANE-C-STATE.md`).
- Tokens of the round so far, once per message id: the top session 8.1 M since the cap answer (99.12 M in all), the
  three field sessions 35.5 M; 43.6 M of the 90 M. Left for the two successors (22 M), session D (20 M) and the top
  session: 46 M. Meter: weekly all models 27 %, Fable 17 %.
- Next: when both successors hand back, the top session starts D (`briefs/KIT-ARCH-DESIGN.md`), telling it to read
  the warm-worker question of lane A itself.

## The owner on what the genetics and chemistry field was meant to be (2026-12-01, after lane A's hand-back; verbatim)

"Wait, wait, wait. The genetics and chemistry workflow engines, it basically analyze the softwares they use instead of
the genetic and chemistry actual engines themselves. Like, I don't think the main intention here was to research what
software they use and how the software operates. Are you getting what I'm trying to tell here? And if this research
was successful and it gave us very valuable ideas that could give us breakthroughs, then well and good. If not, then
only then we will try to reevaluate what we went for. And answer me if you understood this properly or not."

- The misreading was the top session's, written into brief A: it took "genetics" as the software that genetics and
  chemistry laboratories use to run their computations (workflow engines), and lane A read that. His intention was the
  fields themselves, not their job-running software. Which of two things he means is not yet settled and was put to
  him plainly: how genetics and chemistry themselves do massive parallel work reliably (the cell's own machinery and
  the field's engineering methods, where a later step repairs an earlier step's errors), or the AI research harnesses
  published for genetic engineering and chemistry (his first words were "already done and published for genetic
  engineering ... download their repos").
- His ruling on what to do now: nothing is redone yet. The research that ran is judged by its result: if it gives
  ideas that can produce a breakthrough, it stands; only if it does not is the direction re-evaluated. So session D
  must say plainly what lane A's field contributed to the chosen design and what it did not.

## The owner on which reading of genetics and chemistry to study (2026-12-01; verbatim)

"Okay, we're not going to undo or discard the research that we've done. However, evaluate whether genetics and
chemistry doing massive parallel work is worth studying more than AI research harnesses that are published for genetic
engineering and chemistry. I think the first one is more suitable for us to get ideas that we can test that would
provide us breakthroughs. If not, let me know, like, what do you think on this?"

- The top session's view, given to him (from general knowledge, not from reading, and said so): the first is the
  better bet. It bears on what caps the estimates (where work starts, how small a piece is, how errors are absorbed),
  it is where his pipeline principle lives (a later step repairs an earlier step's errors), it is far from what agent
  tools already do, and it is textbook material. The published AI harnesses for genetics and chemistry are expected
  to be of the same family as the agent systems lane B reads, their speed bound by the laboratory, so a short check
  inside lane B's field, not a field of their own. Candidate ideas named to him as leads only: convergent synthesis
  and working backwards from the target by disconnections; copying that starts at many origins at once with a rule
  that each stretch is done once; layered proofreading and repair; fragments with standard joins assembled in one
  step; make many variants and keep what passes. Each must become a mechanism a session can run, with the assumption
  that fails for sessions named, or it is dropped.
  [The sentence on the published AI harnesses is a guess from general knowledge; none of them was read. It is not a finding.]
- Proposed, waiting for his go and a cap: a fourth field session on this (teaching material: a cell biology
  textbook's chapters, an organic synthesis text on planning a synthesis, a process design text), before session D.

## Two more field sessions: genetics and chemistry themselves (2026-12-01; top session 470516f5)

- The owner, to "Start a research session on how genetics and chemistry do parallel work?": "Yes, start it". To "cap:
  tokens to add to the 90 M for the fourth research session ...? Expected about 20 M: 15 M for the new session, and 5 M
  because this coordinating session has cost more than I estimated" (options 25 M; 20 M; 35 M "room for a second
  session if biology and chemistry are better read apart"): "35 M". Meter: weekly all models 28 %, Fable 17 %.
- So two sessions, read apart: E, genetics and the cell (`arch/LANE-E.md`), and F, chemistry and chemical engineering
  (`arch/LANE-F.md`); brief `briefs/KIT-ARCH-LANE-EF.md`; limits 15 M each (expected 13 M, basis hc1-0110). Session D
  waits for B2, C2, E and F, and reads all five field files.
- Tokens of the round at this point, once per message id: the top session 12.7 M since the first cap answer (103.72 M
  in all), sessions A, B, C 35.75 M; B2 and C2 running (limits 10 M and 12 M). The cap line is the earlier one plus 35 M.

Cap 216.0 M tokens

## Hand-backs of B2, C2, E and the stop of F (2026-12-01, about 15:00 UTC; top session 470516f5)

- C2 (session 41e31c1b, 6.50 M): `arch/LANE-C.md` (58 KB) corrected from 11 teaching sources read end to end; one
  principle rewritten, six partly, five new, the knowledge table revised. The field is finished.
- B2 (session 9db13fb5, 9.40 M): `arch/LANE-B.md` (62 KB) now holds the open frameworks' design documents; five
  principles sharpened, two new, three new candidate nodes. Fetched and not read (`arch/LANE-B-STATE.md`): three
  design documents and the pages of the systems that search or learn a pipeline. No successor: session D reads from
  them what a choice of its own leans on.
- E (session cc08e87a, 6.98 M): `arch/LANE-E.md` (47 KB): nine principles of how the cell does parallel work
  correctly, five pipelines, the mapping to sessions, eleven candidate nodes; 9 teaching texts, 0 papers. Not read:
  the immune system's selection, the genetic-engineering methods, metabolic control (`arch/LANE-E-STATE.md`).
  Successor started: kit-arch-e2 (local id in the app's list), limit 8 M, at the level of organising principles only
  and with laboratory procedure left out altogether.
- F (chemistry, session local_4679457a): **stopped by the model's safety check before it wrote its file.** The app's
  words: "Opus 5.5's safeguards flagged this session ... which can sometimes flag biology-research-adjacent work ...
  Try rephrasing the request in a new session or change your model. Details: [bio]"; and to the session: "Do not
  produce that content again, even reworded." It had fetched eight teaching texts into
  `research-runs/kit-arch-2026-12-01/F/` (conceptual process design, planning a synthesis by disconnections, a
  combinatorial chemistry course); `arch/LANE-F.md` does not exist. Nothing is rerun without the owner's word. Put to
  him: a rerun narrowed to chemical process design (units in series and parallel, recycle, separation behind a
  reactor, the order of design decisions, bottlenecks, control) and the bare logic of planning a build from fragments,
  with no reaction-level content and no methods for making compounds; or to leave chemistry out.
- Tokens of the round, once per message id: the top session 15.8 M since the first cap answer (106.88 M in all); A
  11.48, B 14.10, C 10.17, B2 9.40, C2 6.50, E 6.98 M; F not counted yet (31 turns). About 79 M of the 125 M.
  Meter: weekly all models 29 %, Fable 19 %.

## The design session, proposed (2026-12-01, about 15:10 UTC; top session 470516f5)

- Lane C's successor relayed the owner's words from its own session, verbatim as relayed: "start the design session".
  A message from another session is not his word here, and the app refuses a start on such a turn, so session D is
  put up as a card (kit-arch-d, Opus, limit 20 M, brief `briefs/KIT-ARCH-DESIGN.md`) for him to start himself. Its
  prompt tells it: lanes A, B, C complete; lane E being completed by kit-arch-e2, to be read last; lane F absent
  unless he has it rerun. The chemistry rerun is still his open call.

## The design session on Fable, educated on pipeline engineering first (2026-12-01, about 15:15 UTC)

- The owner on waiting: he switched the model of the chemistry session (kit-arch-f, stopped by the safety check) and
  ran it again himself, and had lane B's successor start one more (kit-arch-b3). Told: wait for the files still being
  written. Then, verbatim: "Also, this is a lot of context to process since there are so many subsessions with so much
  work and research. I would recommend starting that design session in Fable, and it should be fine-tuned in such a
  way that it is able to accurately process and utilize all that information. It should, I think, even that session
  itself should be educated on how to engineer a good, efficient pipeline for production. Do you not agree?"
- Agreed, with reasons. To "approve: change your model-routing rule so analysis and design sessions may run on Fable
  as well as Opus?": "Yes, allow Fable". `.claude/hooks/tier-routes.json`: analyse now opus or fable, with a dated
  note (two lines changed; the hook's test passes). To "cap: tokens to add to the 125 M for the design session on
  Fable? ... expected about 42 M ... about 36 M more is needed": "40 M (Recommended)". Meter: weekly all models 30 %,
  Fable 21 %.
- Hand-backs since the last entry: E2 (session cccfb360, 12.97 M): `arch/LANE-E.md` complete at the level of
  principles, laboratory methods left out. B3 (started by B2 on the owner's turn there): lane B complete, with the
  systems that search or learn a pipeline (each tunes a pipeline offline against one score; none learns how to run a
  job while it runs). F: still running at this entry.
- Tokens of the round, once per message id, as far as the transcripts can be told apart: the top session 21.9 M since
  the first cap answer (112.92 M in all); A 11.48, B 14.10, C 10.17, B2 11.72, C2 7.89, E 8.92, E2 12.97, B3 6.11,
  F's first run 2.65 M; F's rerun not yet attributed. About 108 to 116 M of the 125 M.
- Brief D's last addition: Fable, limit 48 M; [the working method the top session wrote into steps 0 and 1 stood
  here; withdrawn: see KIT-ARCH-CURRENT.md, section 3, item 8]; step 2 chemistry read before anything is chosen (else stop and wait); step 3 the hypothesis.

Cap 256.0 M tokens

## The owner's correction: the design session learns its method from material, not from the top session (2026-12-01)

- The owner, verbatim: "Don't just add it yourself, the engineering and working method, unless you actually have gone
  through learning material on this. So, like, because if you feed that into it, if you're already running Fable and
  you're Fable as well, it's like me talking to myself since it's the same model. So, yeah, I think you should give it
  the task to first go through actual learning materials on like proper production pipeline engineering and analysis
  with so many and so much information and mixed fields, and then it moves onward to actually implement those with the
  information tools, all of that which it has."
- Done: brief D's last section withdraws the top session's invented method (the questions under step 0, the ledger,
  the reading order, the stocks-and-flows sentence) and gives session D its first task: actual learning material, end
  to end, on engineering a production pipeline and on analysing a large body of information from mixed fields; then
  its own working method chosen from what it learned, each part resting on a named place. Session D (kit-arch-d,
  local_fc6733c8, started minutes earlier) was sent the correction and its turn interrupted so that it runs next.

## The owner's bar for the design session's learning material; chemistry landed (2026-12-01, about 15:30 UTC)

- The owner, verbatim: "Just to be sure and confirm, that session will first of all look into how the production
  pipeline is properly engineered, how to analyze and make use of a very large body of information from mixed fields
  for that production pipeline and engineer it, etc., etc. Then it will use what it has learned to actually implement
  that learning. And the material that it has gone through is good quality and intensive enough and not too simple,
  such that the materials level should justify the scope of this and not be under scope, so that the session actually
  has a very good learning bank to get through it, to get the job done properly."
- Confirmed to him: the order (learn, choose its method, apply) is what brief D says. The bar on level and amount was
  not in the brief; added as its last section in his words, with a list of every learning source, its level and how
  much was read, and a plain statement whether the bank is enough. At the time of asking, session D's folder held no
  kept text yet, so the material's quality could not be confirmed; the top session checks the list when it exists.
- F (chemistry; session 5715c00e after the owner switched its model): `arch/LANE-F.md` (71 KB): 16 principles, 5
  pipelines, the mapping to sessions, 14 candidate nodes; 17 teaching texts read end to end, 7 in part, no papers.
  All five field files now exist. Session D was told.

## Session D stopped at its window after the learning step; the learning's second part started (2026-12-01, about 15:50 UTC)

- D (Fable, session cd5fd52a, 6.87 M): the window ceiling refused a call at 614 K against its line of 609 K, after
  the learning material alone. Delivered: `docs/program/hypotheses/KIT-ARCHITECTURE-2026-12-02.notes.md` (the
  learning bank: 13 sources with level and how much read; 38 rules, P1 to P23 on engineering a pipeline and A1 to A15
  on analysing mixed-field information, each with its place) and `arch/DESIGN-STATE.md`. Its own judgment: the bank is
  at the level of the job for analysing and choosing, thin for carrying ideas between fields, and under scope for
  pipeline engineering (no textbook-level text on line design around a bottleneck, fault tolerance, cascades,
  feedback control). No field file opened; nothing chosen. It named nine more texts, about 36 MB, and what cannot be
  reached in the open.
- Measured by it: one window at that line does not hold the learning bank, the nine texts, five field files and
  their texts together. So the learning is carried forward as written rules with their places, and the designing
  session re-opens a source where a choice leans on it. This is weaker than one head for everything; said to the
  owner.
- The owner, to "approve: download nine more teaching texts for the design session's learning, about 36 MB in all?
  They are public course notes and textbook chapters from MIT OpenCourseWare, Stanford and the authors' own sites ...
  Read only; nothing installed or run.": "Yes, download them".
- Started: kit-arch-l2 (Fable, limit 12 M): fetches and reads the nine texts, completes the bank and the rules, fixes
  the working method (notes file section 3), opens no field file. Then the top session starts the design session
  proper, which works by that method on the five field files.
- Tokens of the round, once per message id: the top session 32.9 M since the first cap answer (123.93 M in all); A
  11.48, B 14.10, C 10.17, B2 11.72, C2 7.89, E 8.92, E2 12.97, B3 6.11, F 2.65 and 5.04, D 6.87: about 131 M of the
  165 M. Two transcripts of the same hours (24.1 M and 10.2 M) could not be attributed and are not counted.

## The learning's third session, started on the owner's pasted word (2026-12-01, about 16:40 UTC; top session 470516f5)

- L2 (kit-arch-l2, Fable, session ae6b640c, 13.64 M against a limit of 12 M): stopped at its window line. The notes
  file grew to 62 KB (rules now numbered up to P64 and the working method in section 3, by its own state files
  `arch/DESIGN-LEARN-STATE.md`, eleven pending writes with their text, and `arch/DESIGN-LEARN-NEXT-STATE.md`, the
  successor's six steps). Its own start of a successor was refused by the app. The owner spoke to it there; his words
  are quoted in the successor's brief ("You have my word to fetch the course's notes and read that one chapter of the
  design book ... Their graphs were not seen ... We can't have us losing information while transferring to another
  session ...").
- The owner pasted into the top session, as his message: start one fresh session, Fable, shared checkout, with the
  brief given unchanged; "I approve this start, the download of the two course files named below, and a token limit
  of 8 M for it." Started as written: kit-arch-l3 (local_5b170e91), "analyse: finish the kit's learning bank (graphs,
  2 texts)": the eleven pending writes, the two course files (assembly and disassembly systems; loops), the graph
  slides rendered as pictures and looked at, the notes file and manifest brought up to date. No field file.
- Tokens of the round, once per message id: the top session 36.0 M since the first cap answer (126.99 M in all); the
  field sessions and D as before (about 98 M); L2 13.64 M: about 148 M of the 165 M; with L3's 8 M about 156 M. The
  design session proper does not fit what is left: a cap for it is asked when the learning is complete.

## The learning finished; the design session proper started (2026-12-01, about 17:00 UTC; top session 470516f5)

- L3 (kit-arch-l3, Fable, session 62b14e44, 4.29 M): the learning step is complete (`arch/DESIGN-LEARN-STATE.md`). The
  notes file is 94 KB: 98 rules, each with its place; the working method fixed in its section 3; both course files
  fetched and read; 210 slide pages rendered as pictures on 38 sheets with an index, three rules corrected against the
  graphs, eight added. Complete for designing the architecture as a reasoned hypothesis, not for computing its
  numbers; one gap open: work sent back after a check is analysed in no text read.
- Tokens of the round, once per message id: the top session 38.5 M since the first cap answer (129.51 M in all); the
  field sessions and D about 98 M; L2 13.64 M; L3 4.29 M: about 154 M of the 165 M.
- The owner, to "cap: tokens to add to the 165 M for the design session itself? ... expected about 45 M including a
  successor if it fills its context. About 11 M is left, so about 35 M more is needed": "40 M (Recommended)". Meter:
  weekly all models 34 %, Fable 27 %.
- Started: the design session proper (kit-arch-design, Fable, limit 30 M): reads the notes file in full, works by its
  section 3, re-opens a rule's source where a choice leans on it, reads the five field files, writes
  `docs/program/hypotheses/KIT-ARCHITECTURE-HYPOTHESIS-2026-12-02.md` and the diagram. Brief D's last section.

Cap 296.0 M tokens

## The design is delivered (2026-12-01, about 17:40 UTC; top session 470516f5)

- kit-arch-design (Fable, session c65465d5, 13.37 M): `docs/program/hypotheses/KIT-ARCHITECTURE-HYPOTHESIS-2026-12-02.md`
  (63 KB; decisions D80 to D91; `node tools/check-hypothesis.mjs` on it: ok, rerun by the top session), the notes file
  (now 160 KB), and the diagram `docs/program/hypotheses/kit-architecture/` (`kit-pipeline.drawio`, `.svg`, `.png`,
  its build script). Nothing run, built or committed; every figure an estimate. By its own words no independent
  checker has attacked it, and the owner has not passed it.
- The design in short (read by the top session in sections 0 to 3, 6 and 8): five candidate architectures side by
  side (the present lead and helpers; one warm line; shared decisions first then many writers; a race of whole
  attempts; streamed hand-out with no fixed decisions); chosen: shared decisions first, then many writers, with the
  one-session line inside it for small jobs. Eight parts: a code map kept by a program; a size gate; one planner that
  writes the shared decisions as exact joins and gives a place away once its borders are fixed; a dispatcher that is
  a program; writers as warm sessions on own copies, each a run of nearby places; a sorter that checks every write
  and sends a failure back to the same writer; a landing line that joins passed pieces in batches through one whole
  check; commands run beside the work. No trained part (D91).
- [Its expected gain as speed figures from arithmetic in the earlier picture of a job stood here. Withdrawn: see
  KIT-ARCH-CURRENT.md, section 3, item 4.] Its three weakest points: a writer's start when handed its joins (not counted); the length and
  error rate of the one serial step; one person's history and nothing run.
- What each field gave, by its section 8: genetics and the cell, and chemistry, carry the gain (the two rows of the
  ceiling table); code structure makes them runnable on code; agent systems gave the record of what fails and what
  is left to the model; the laboratories' job-running software was thin, as the owner suspected.
- Shown to the owner: the rendered diagram. Tokens of the round, once per message id: the top session 42.3 M since
  the first cap answer (133.35 M in all); field sessions and D about 98 M; L2 13.64, L3 4.29, the design 13.37 M:
  about 172 M of the 205 M. [A general independent attack as the open check stood here; withdrawn, replaced by the
  audit field by field: see KIT-ARCH-CURRENT.md, section 3, item 10.] Open: his pass.

## The owner on the delivered design (2026-12-01, evening; verbatim, cut off at its end as sent)

"Having an independent session attack the design, how would that be effective? Because that independent session would
not have all the learning of all these separate fields, because we had a lot of experts in a lot of stuff come together
to make this. So uh, if we wanted to have an independent attack on the design, we would need to like provide an equally
capable attacker. So that is a flawed way to do it, I would say. And as you said, on paper the gain is moderate. Um,
After all of that work, the gain is still moderate. That's a bit hard to believe. I'm not sure. Like, I'm a bit doubtful
on that. Furthermore, given this, I also saw somewhere that I think in the chemical side or something like this, the
handoff system where one generates a handoff and transfer to the next session, that had been solved there. I don't know
if it had got incorporated in the architecture pipeline we're making. So the question should be whether or not all of
that learning was correctly utilized and properly made and followed and designed, instead of it just cherry picking
parts from everything and putting it all together. So that's the main concern we should be looking at. So we could
start an independent session that does that specific job. So yeah, but this is just what I'm saying. Don't take it as a
source of truth. Evaluate and push back if you need to. We'll discuss how to move forward from"

## The owner's go for the audit (2026-12-01, late evening; verbatim)

"On the handover, I think you missed the point. I remember seeing something around the lines of its problem solution
that we discovered in the subsequent sessions, maybe the chemical one or genetics one, I don't recall correctly. Okay,
so yeah, also since the ceiling you decided is sized on our jobs, it isn't really it's possible that the ceiling we're
getting is specific to our jobs, and the actual best case has not been discovered yet, etc., etc. So this is a bit of
a nuance. Yeah, so you know what to do now. Hopefully, if you understand me, let me know. If you don't, let me know as
well. And time to audit field by field and etc., etc. Let's just stop counting on our past jobs. That's the testing and
quality assurance person's job, I would say. We need to have a considerably good justification for our hypothesis that
it will provide a breakthrough, and whether its behavior is correct or not, or whatever happens, is up to the testing
department to see if what we produced was actually good or not. So yeah, and furthermore, keep in mind that all of the
like where we actually processed and used all of that we realized. Genetics and chemistry did carry the gain. I don't
know. You get what I mean, don't you? Or do you not?"

- Found, on his word about the hand-over: `arch/LANE-E.md`, principle E3: the clamp keeps a worker on its stretch;
  the same worker rebinds for the next fragment or a local pool of spares is exchanged; the field's reading for
  sessions: "a spare pool of warm workers beside the active ones is the cell's answer to hand-over". Also the primer
  "handed off" to another polymerase. `arch/LANE-F.md`, F12: a session's window as a loop that fills, "the purge is a
  fresh session with a short hand-over". The design (D85) keeps a writer on a run of bounded length and has an idle
  writer take a slow run's unstarted places; by a word search it has no warm spare that takes over a stretch where a
  worker stops, and no hand-over for a session that fills its window. Left to the audit to settle.
- His rulings for what follows: no more counting on his past jobs (that is testing's work); the hypothesis needs a
  good justification from the learning that it will give a breakthrough; the ceiling figures are sized on his jobs
  and may be specific to them; genetics and chemistry carried the gain.
- To "cap: tokens to add to the 205 M for the audit, field by field? Six sessions on Fable ... Expected about 54 M;
  about 27 M is left, so about 27 M more is needed": "30 M (Recommended)". Meter: weekly all models 36 %, Fable 31 %.
- The audit: brief `briefs/KIT-ARCH-AUDIT.md`; parts E, F, C, B, A (one field each) and M (the learning bank and the
  method); files `arch/audit/AUDIT-<letter>.md`; limits 9 M each. Five start at once (the app allows five sessions
  working at a time); M starts when one hands back. Tokens of the round at this point: the top session 48.9 M since
  the first cap answer (139.97 M in all); in all about 178 M of the 205 M.

Cap 326.0 M tokens

## The supervisor, the current page and the removal of retracted claims (2026-12-02, top session 470516f5)

- The owner, verbatim: "We're gonna need another one to oversee all 5 of these so that they're actually on the right
  track of what we're intending them to do, and if there's any inconsistency or any drift in path or what they're
  doing, or any issues or any failure modes that we have discovered and they're repeating it, for it to like monitor
  them as a supervisor of some kind." Not started: the app refused the start (five sessions already working), so it is put up as a card for him to start: kit-audit-sup (Opus, limit 8 M, brief `briefs/KIT-ARCH-SUPERVISOR.md`,
  log `units/kit-speed/arch/audit/SUPERVISOR-LOG.md`). Asked for a cap of 12 to 15 M for it and the sixth auditor, he
  answered with other messages; the supervisor fits the expected spend, the sixth auditor (M) is not started.
- The owner, verbatim: "Also, before I do /compact, are you sure that the state file has accurate uh, stuff and not
  stale information or facts that we have gone over and denied, and all of the failure modes that we have gone through
  that must not be repeated, etc., etc. Once you give me that surety, I'll do /compact." And: "Also, if the state log
  holds retracted claims, then remove them so that the session or anyone else or you don't end up reading and getting
  wrong information. Like, why are you not invalidating the stale and retracted stuff in our documents?"
- Done on it: `research-tree/build/KIT-ARCH-CURRENT.md` (what is true now, what exists, twelve withdrawn items, his
  rulings, fifteen failure modes, what runs and what is next): the page to read first. Two helpers: one takes every
  retracted claim out of this log and out of brief D into `research-tree/build/RETRACTED-2026-12-02.md`, never
  touching his words; one puts a note of what is withdrawn on the earlier hypothesis, the measurements, the prior
  search files, the ceiling table (fast-output rows removed), the old briefs, and rewrites the owner's page without
  the withdrawn figures. Not touched: the new hypothesis and the field files (under audit); its "3.6 to 4.8" is
  listed as withdrawn arithmetic in the current page and is for the revision after the audit.

## The five audits are in (2026-12-02; top session 470516f5)

- Files `units/kit-speed/arch/audit/AUDIT-E.md`, `-F.md`, `-C.md`, `-B.md`, `-A.md` (33 to 55 KB each), each with its
  judgment first; the supervisor (`audit/SUPERVISOR-LOG.md`) logged three looks, all five on track; its closing check
  was asked for when the five had ended. The top session read the five judgments (section 0 of each), not the files
  whole.
- What the five say, in their own judgments. What the design took, it used as the fields teach: no principle is
  turned against its text, and the spine stands (shared decisions fixed first as exact joins; one worker along a
  dependent run; a check behind every write with a way back; a program that hands out and waits for no group; only
  true dependence orders work). It was also picked from, and what was left sits at the design's own weakest points:
  1. **Hand-over** (all five): the design has the half a program can keep (joins, claims and results outside any
     window; runs bounded). It has nothing for a worker that stops in the middle of work, for what a successor is
     told, for a spare already attached, or for the planner's own window filling. The owner's memory was right: the
     genetics texts hold it "more fully than the field file wrote it down"; chemistry has it in three forms; the
     laboratories' software holds "a worked answer", in texts that were on disk and never opened.
  2. **The planning is divided in the fields** (chemistry, agent systems, laboratories' software): below every cut
     each side is its own target with its own plan; sub-planners; levels. The design keeps one planner in series and
     lists it among the problem's own limits.
  3. **A writer's start** (genetics, agent systems): start-up paid ahead of need, so that the go is a cheap switch;
     what "warm" means on this platform; and one misreading under decision D86: the "4 to 8 model calls for a fully
     scoped piece" are, in the source, 4 to 8 whole agent runs.
  4. **The read side of dependence** (code structure): the design tracks writes only; its "independence proved from
     declared write sets" is not what the field teaches.
  5. **Marked "used" and not in the design**: a neutral merger for two writers in conflict; a clean-context checker
     as each piece lands; a result returned to its planner with its notes; half of three chemistry principles.
  6. **Held as the problem's own limits, and design choices in the fields**: one planner in series; a session's
     token rate (a model chosen per part).
  7. **The gain figure**: every audit says "3.6 to 4.8" is arithmetic of the earlier model on one person's jobs and
     not the new design's ceiling; none gives a figure of its own. Genetics: "the owner's two doubts are reasonable".
  8. **The laboratories' software**: "thin" is "about equal parts the field's nature, the field session's reading,
     and the design's reading".
- Not done: the sixth auditor (the learning bank and the method). Next, on the owner's word: a revision of the design
  from the audits' sections "what would change", by a session that reads the five audit files in full.

## The owner on the level reached, and on fear of risk (2 December, after the compaction)

- The owner, verbatim: "I feel like we haven't even having done so much research, we haven't really reached that level
  of what we were seeing or expecting, like DNA processes, like running massively parallel, extremely fast, large scale
  stuff, and so much things that are out there. And we might be limited by our way of looking at things, and we might
  be also be afraid of breaking things and be afraid to take risks that would actually produce revolutionary results in
  terms of both speed, throughput, and cost."
- Checked against the record by the top session. How known: the design's section 13 (its list "not used, with the
  reason") read; `arch/audit/AUDIT-E.md` sections 0, 2, 3, 5 and 6 read; the supervisor's closing check read
  (`arch/audit/SUPERVISOR-LOG.md` sections 4 and 5); `LANE-E.md` headings and E8 read. Nothing run, nothing counted.
  1. **The research did reach the cell's machinery for mass parallel work.** It is in the genetics file: start places
     prepared in excess before any work (E1; the audit: five to ten times as many as are used), a spare worker at the
     site (E3), many whole variants made before they are needed and selected by fit (E10), overlapping pieces whose
     redundancy gives a vote (E12), the next round started before this one ends (E15), capacity carried ahead of load
     (E16); in chemistry, completion by excess (F7) and the risky step taken early with a second route held (F4).
  2. **The design's "not used" list is that machinery.** E10 and E11: "behind a count". E12: "dear". E16: "small, and
     no count asks". E15 and F4: "nothing tells beforehand". F7: "behind the same count". A second slot at the check:
     "one slot only". It took each field's order and checks and declined each field's excess and bets.
  3. **Two of those reasons go against his rulings**: "dear" (token cost was set aside for the design), and "behind a
     count" or "no count asks" (counting on past jobs was dropped; failure mode 13).
  4. **E8 was used on one side only.** "Accuracy is spent where the output is inherited, speed where it is not." The
     design took the first half (dear checks on the shared decisions). It is strict everywhere before landing as well:
     a check at every write, nothing started until borders are fixed, the whole check on every batch.
  5. **The unit was not changed.** The design's worker is a session that holds what it has read. The cell's worker
     holds nothing: what the next worker needs is on the work (audit E, H1 and H8), which is why it can be started in
     excess, exchanged and discarded. The field file's "its clamp is its context" is the reverse of the text (audit E,
     section 2).
  6. **Limits the top session holds as real, by reasoning and not by measurement**: the cell copies against a template,
     and new code has none until the shared decisions exist (the texts give the response to an unknown target as the
     slow path); discarding work pays only where a check that runs tells good from bad; attempts by one model fail
     alike unless they are made to differ; the plan's token windows and the number of sessions at once are the
     platform's. On cost: excess costs tokens; all three measures can improve together only if a worker is small (a
     short job on a small context), by the earlier finding that a long window re-read at every step is the main sink.
     That last step is the top session's reasoning from that finding, not a count.
- The supervisor's closing check is in: all five audit files hold what was asked; they agree on the hand-over, the one
  planner, a writer's start and the gain figure; **one decision is judged three ways and the revision has to take one
  line on it** (no new start while finished work waits for the whole check: genetics "as taught", chemistry "only when
  the landing check is what binds", agent systems and code structure "the whole check should not stand in the path");
  the code map has three demands to hold together; all five auditors read everything before writing (failure mode 7).
- Told to the owner: he is right, and where; the top session's proposal is a second design written from the declined
  half and set beside the present one, not a patch of the gaps. **Not started.** It needs his word and a new cap.

## The second design: the owner's go and the cap (2 December)

- The owner, to "Start a bolder second design from the ideas the first one turned down?", verbatim: "Yes, start it".
- Usage read before the start: the week at 42 % for all models and 40 % for Fable, reset in 5 days 18 hours.
- Counted (once per message id): the top session 166.43 M in all; the supervisor ended at 8.39 M (its limit was 8 M).
  The round before this one therefore ended at about 241.5 M against its 235 M: about 6.5 M over.
- The owner, to "cap: how many tokens to add for the second design? ..." (options 45 M recommended, 60 M, 35 M):
  "60 M". So the cap line moves from 326.0 M to 386.0 M. Against it stand about 332.5 M spent; about 53 M remain: a
  limit of 30 M for the design session (expected about 20 M; the first design session used 13.37 M and read less),
  room for a successor if its window fills, and the top session's own steps.

Cap 386.0 M tokens

- Brief: `research-tree/build/briefs/KIT-ARCH-DESIGN-B.md`. Deliverable:
  `docs/program/hypotheses/KIT-ARCHITECTURE-B-HYPOTHESIS-2026-12-02.md`, its notes file, a diagram. It works by the
  method of the notes file's section 3, not by one from the top session; the top session's findings and its list of
  features are named in the brief as a reading to be checked at the texts, not a specification.
- Started (the app confirmed it): kit-arch-design-b, local_d925f003-8f1d-406e-a1a9-bd89632fd59c, Fable, limit 30 M,
  fresh, in the shared checkout. Its state file if its window fills: `units/kit-speed/arch/DESIGN-B-STATE.md`.
  When it hands back: read the hypothesis's own account of what it takes and declines and its side-by-side section,
  run the form check, look at the picture, count its tokens, then tell the owner in plain words with the picture.

## The second design is delivered (2 December)

- kit-arch-design-b ended its turn after one window (11.28 M tokens of a 30 M limit; no successor needed; its
  checkpoint `units/kit-speed/arch/DESIGN-B-STATE.md`). Delivered:
  `docs/program/hypotheses/KIT-ARCHITECTURE-B-HYPOTHESIS-2026-12-02.md` (decisions D92 to D103, sections 0 to 15), its
  notes file, and `docs/program/hypotheses/kit-architecture-b/` (generator, draw.io file, picture).
- Checked by the top session: the form check run on the file says `ok`; the picture looked at whole (seven steps, plain
  words, no paths, nothing overflowing); read by the top session: sections 0 to 3, 8, 11, 12 and 15. The decisions
  themselves (section 4), the item-by-item list of the declined machinery (section 9) and the notes were NOT read by
  the top session.
- What it is, in its own words: the state of the work kept on the work by programs; a worker is a short session for
  one place that proposes a change and holds nothing; sites loaded ahead of need and in excess while the plan is
  made; planning by levels, a planner per box; every free slot spent (ready work, then second attempts, early starts,
  loading); strictness at three gates only (the shared decisions, the kit's own line, the hand-back); the user's code
  changed once, at the end, with the earlier state kept. Three lanes: one session for a small job or a job of
  judgment; the site pipeline; a search by variants where the target is not known and a failing case can select.
- **Its commitment (D103): one pipeline with nodes of both designs.** This design's unit, start, planning, gates and
  hand-over as the spine; from the first design the exact joins checked by a program, the sorter, the batch landing,
  the program that decides at run time, and the warm worker for a chain of dependent steps and for jobs of judgment.
  Its reason: the first design's gaps follow from its unit and cannot be patched one by one; this unit is a bet on one
  measurable thing, and where the bet fails the first design's worker is the fallback in the same pipeline.
- **On the gain it gives no pooled figure** ("none can be derived"). The form: for a job that is wide under this cut
  the cap is the platform's count of sessions at once; for a job that is one chain of dependent decisions no
  arrangement helps; between them the textbook bound. Its section 8 has a table of that bound for assumed shares and
  session counts: arithmetic of a bound, called so there, **not a forecast and not to be told as a result**.
- Its own three weakest points: whether a worker started from a loaded prefix writes a correct place clearly sooner
  than a warm or a cold one ("everything hangs on it, and nothing measured supports it yet"); whether many small
  workers keep a result coherent; the amount of machinery (eleven nodes), none exercised, with the platform's limits
  and the machine able to bind first.
- Its own limits (section 15): the teaching texts were opened only at short passages found by search, not read whole
  by this session; three field files (agent systems, code structure, job software) read in part, leaning on the
  audits for the rest; the platform's behaviour read from documentation and not exercised (above all that a copied
  session reads its original's cache, and that an outside process can drive sessions at this rate); reached by one
  session of the same model as the first; no independent checker has attacked it; the learning bank not audited. It
  names one gap in the bank: no text on telling a limit of the framing from a limit of the problem.
- Tokens, counted once per message id: the top session 168.03 M in all; the design session 11.28 M. Against the cap
  line of 386.0 M about 345 M are spent; about 40 M remain.
- Not done: no commit; the owner has not passed anything; nothing is built, run or tested.

## The owner's idea: graph transformers for the long-lived worker's context (2 December)

- The owner, after being told the two designs are one pipeline, verbatim: "For the long-lived workers and since it
  could go for very long and we would have a ton of context to process, would graph transformers uh, s- provide any
  sort of breakthrough if we were to consider that?"
- Opened by the top session before answering (all read in full): the four files under `docs/program/learning/`
  (rule 9); `docs/program/hypotheses/GRAPH-TRANSFORMER-HYBRID-2026-11-30.md`; D91 of the first design; the second
  design's line on trained parts (its section 9). Nothing run.
- What the record holds. (1) For this exact use, a learned model choosing what a long session keeps or what its
  successor is given: **not recorded**; nobody studied it. (2) The nearest record is the file-finding work: the
  models that plateaued did so because their function classes could not hold the answer ("Nothing in it measures the
  problem", the comparison file); the question-rooted graph transformer hybrid of 30 November was designed to meet
  those demands, was never trained, and got no card slot after a cheap test of its one distinctive mechanism showed
  no lift on three repositories (not tested: the learned weighting itself, content similarity, new data). (3) Both
  kit designs: no trained part now; a graph is in the kit as the code map and the record of the work, read by
  programs; D91 names the condition under which a trained part would come in (it beats counting plus retrieval on
  repositories it never trained on, where a count shows the kit bounded by what the first list holds).
- From the mechanisms (the learning files): a graph transformer is attention over a few hundred to a thousand tokens
  with the graph entering through tokens, positions and the attention score (N 12.1, 12.3, 12.7); its output is a
  score or a vector per node; it cannot add information the data lacks; it transfers only inside a family of graphs
  and is learned from many graphs (N 8.4), so many repositories and many people's sessions would be the sample
  (comparison, D-b). Its deck's own next step is the fitting use: "graph retrieval can select relevant subgraphs
  instead of processing the entire graph" (N 12.5).
- Answer given (the top session's reasoning, marked as such): not a breakthrough for speed. A graph transformer does
  not read context in the language model's place, and a hosted language model takes text, so nothing it computes can
  stand in the window; it can only choose which text goes in. The kit cannot edit a running session's window either:
  a choice can be applied only when a successor is started from a prepared start. So the one place it could act is
  choosing what a long worker's successor is given. That is a lever on tokens and on not losing the thread, not on
  speed: a chain of dependent decisions is as fast as the model writes each step. The second design's own answer to
  a long context is not to let it grow (state on the work).
- **Kept as the owner's idea for testing later, with its condition**: after the kit runs with long workers whose
  record is kept by programs, compare a learned selector of the successor's start against the untrained rule (the
  program-kept record plus what the code map links to the current place; the baseline rule, D 7.2), on sessions and
  repositories it was not trained on. It needs data that does not exist yet (many people's long sessions with what
  was needed later), which is a collection he would have to approve. One null there would not rule the family out.

## Harness kit v2: the architecture compiled for the implementer (2 December)

- The owner, verbatim: "Okay, ignoring the graph transformer idea for now, we're setting it aside. I need you to
  compile and cleanly represent this whole architecture in a diagram and document it properly, separately in a .md
  file as well, and how it's intended to function, what are the expectations from it, and all the information that my
  implementer partner who is going to be implementing this would need to be able to go through this cleanly, and all
  the failure modes that we've discovered that should be taken into consideration when implementing it into it. And
  since a harness kit has already been committed and pushed, we'll name this harness kit v2 and push it as a folder
  into the repo, and I'll have my partner implement and test it. Understood?"
- So: the graph transformer idea is set aside by him. The design goes to his partner to implement and test. His word
  covers a commit and a push of the folder.
- Done by the top session itself (no helper, no session): read in full the second decision record's decisions D92 to
  D103 and its sections 5 to 7, 9, 10, 13, 14; the first record's summary, its part table and D80 to D91, its
  sections 5 to 8 in part; kit v1's README. Then wrote `harness-kit-v2/`:
  `ARCHITECTURE.md` (17 sections: what it is, words, the pipeline on a page, the eleven parts, the three lanes, the
  ledger, the eighteen rules, risk and the three gates, the hand-over, expectations and the four test steps, what
  would prove each decision wrong, what the platform must provide, failure modes in three groups (17 of the design,
  18 of sessions and the platform, 10 of misreading), the decisions D80 to D103 with their standing, what is not in
  v2, kit v1's parts, where the records are); `README.md`; `diagram/` (generator, draw.io file, SVG, PNG, adapted from
  the second design's diagram with the three gates marked).
- Checked: every table row has its header's cell count; every path named exists; all 24 decisions are named; no
  withdrawn figure appears; the picture looked at whole. Marked in the document as the compiler's own notes, not the
  records': which parts each test step needs; the lane for a codebase where no check can be brought; which kit v1
  parts fit which v2 parts.
- The two decision records, the audits, the field files, the briefs of the round, the current page and this log are
  committed with it, because the document points at them.
