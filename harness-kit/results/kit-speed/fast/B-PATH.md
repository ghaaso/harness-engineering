# Kit speed-first round, helper B: the critical path, the hand-out and the check (1 December 2026)

Helper B of the designer session 470516f5, kind analyse, Opus. Brief `research-tree/build/briefs/KIT-SPEED-FAST-B.md`;
the owner's words in `briefs/KIT-SPEED-FAST-COMMON.md` section 1 outrank it. The pass criterion is the one fixed in
`research-tree/build/KIT-SPEED-STATE.md`, section "The speed-first pass criterion"; nothing here changes it.

Read in full: both briefs; 07 heartbeat (whole); 09 Zuul gating (whole); Ekstazi (whole); library c1-0403 to c1-0405,
c1-0329, r57-0403, r57-0319, x05-0303, and r57-0159 (the lane). Read once, the parts leaned on: the criterion, the
hypothesis's time model, D64 and D67 to D70, MEASUREMENTS.md, repair/CHECKPOINT.md, check-speed.mjs, measure/lib.mjs and
counts 5, 7 and 9. Count 12 (B's): `measure/count12-path.mjs`, results in section 6 below and in MEASUREMENTS.md.

## 0. The answer first

- **Width (B1): start every piece's helper at once, decide late whether to use them.** Tokens are free, so the start is
  bought as soon as a piece is named (one helper per piece, up to 20 sessions), and the only cost that can make a split
  slower than stock, the final check and the redo, is decided at a commit gate once evidence exists. Before the commit
  the lead works as if alone, front to back, so a job that never commits ends at W exactly.
- **Hand-out (B2): one line per piece, handed out as named; nothing of a start before naming in the pass run.** The
  pass run keeps every piece named at F (count 12a decides whether a counted spread replaces it; section 6).
- **The check (B3): Zuul's prefix runs on the lane, the last landing's run is the final check, one full run long.** c
  (the job's summed test time, several runs) is replaced by c_run, the job's own longest full-suite run (count 12c).
  Shards across the lane and test selection are printed beside, no pass: selection slows suites under a minute (Ekstazi).
- **Idle sessions (B4): own redo, others' redo, an unstarted piece, then a copy (A's rule) of the piece predicted to
  land last; the take-back becomes a copy.** Finer pieces are uncounted and stay out of the pass run.

## 1. B1. Width with tokens free: speculate at naming, commit at evidence

**Alternatives.**
(a) One session per piece from the start, up to 20, each landing merged as it comes. Strength: every start overlaps the
front and the other starts; the span is F + s + a + check. Weakness: a landing commits the job to the final check and
the redo; where a piece is shorter than that (short jobs), the split ends later than stock. The old fixed rule lost 14
jobs to stock this way (per-job.json); criterion 1 forbids one.
(b) D68 as built (time test alone; the token line was a proposed repair, never in the simulation). Strength: never
expected slower, since the check and redo are inside the prediction. Weakness: it pays a start only after evidence (the
lead's elapsed time on its piece as the lower bound of a), so the start sits on the path after the wait: 74 of 170 jobs
in reach fell short, 85 % reach told the true a (D68 Refuted if). The wait is the cost of a decision that buys the start.
(c) Eager start, late commit (chosen). At naming, one helper per piece beyond the lead's own, reserving pieces from the
far end of the list, up to 20 sessions at once with the lead. The lead keeps the stock path: it works the pieces front
to back as if alone and never waits. A helper's finished piece is held, not merged. A commit gate, evaluated at every
event while nothing is merged, merges the held pieces and switches the lead to the shared list when the predicted finish
with the helpers, taken at its upper value, is earlier than the stock path's. After the commit it is irrevocable.
(d) Heartbeat's timed promotion with a small period. Strength: no estimate needed. Weakness: with tokens free its work
bound (1 + tau/N) no longer matters, so the best period tends to zero, which is (a) with its weakness.

**Why (c) follows.** The field is speculative execution: Zuul "performs speculative execution of test jobs; it assumes
that all jobs will succeed" and discards what fails (09); processors and thread-level speculation run ahead and squash.
In ski-rental terms (03, through D68) the fixed cost was start + check + redo; with tokens free the start is no longer
a cost in the measure judged, so it is paid at once, and only the check and redo remain behind a gate. Heartbeat's
bounds (07 p3, p6) give the same limit: with the work term free, N goes to zero and the span tends to the fully parallel
span with tau per fork; promoting the oldest frame first is the helpers taking the far end while the lead keeps the near
one. 07 p12: irrevocable decisions made before sizes are known harm the span; (c) makes the only irrevocable decision
after evidence. The assumption that fails for sessions: a squash is not free on the path in one way: a helper's start
holds one of 20 slots (helpers of helpers counted), so copies and further splits compete with first copies for slots.

**The gate (what a session can compute then).** While uncommitted, at each event (a helper past its start, a helper's
piece finished, a lead piece finished), with â the mean of finished pieces, or before any, the lead's elapsed time on its
current piece (a lower bound):
- T_stock = now + max(0, lead.ws + â - now) + â · (pieces the lead has not yet done, its current one excluded).
- T_up = the list schedule of the pieces not yet done by anyone, on the lead and the helpers past their start (helpers
  still starting are left out, so T_up is an upper value: their pieces are taken by free sessions), + the lane's wait
  (c_run if K or more landings fall within c_run of the last, else 0) + c_run + R_up, where R_up is D68's redo sum with
  c replaced by 2·c_run (the run and, at worst, one run to tell which piece failed) and divided by (1 - q) (a redo that
  fails again).
- Commit iff T_up < T_stock - EPS and, while â is the lower bound, the gain T_stock - T_up does not fall as a rises:
  the stock path's pieces left exceed the most pieces any one session holds in the list schedule, plus q·rho/(1 - q).
  Then the true gain is at least the predicted one, so a commit is never expected slower than stock. If the gate never
  opens, every piece was done by the lead: T = W.

**Needs.** The pieces and their states, elapsed times, â, c_run (the repository's own full-run time: history, or the
first per-piece run), q and rho (history counts of any person's jobs), K (the lane's slots on that machine), the cap.
Not W, not a in advance.

**Rests on.** Counts 2, 2b, 5, 7, 8; count 12c (c_run); 07 and 09 read in full. Uncounted: the naming cost of a piece
(B2, taken at its least favourable value), the in-piece test share's contention (B3, least favourable).

**Refuted if.** In the pass run a held job ends later than stock (the gate's inequality or R_up is wrong), the share of
the speed limit reached is not above the repaired design's at the same drawn start, or the app refuses 20 helpers.

## 2. B2. The hand-out during the front

**Alternatives.** (a) Every piece named at F (the least favourable reading, the pass run unless counted). (b) Each piece
handed out as the lead names it, as one line of the list; the kit composes the helper's brief from a template, the plan
file and the line, so the lead's cost per piece is the line, not a brief. (c) A warm pool: sessions started at the job's
start that read what every piece will need, then take a piece when named. (d) A fork of the lead at naming.

**Mechanism.** On alike pieces the span is set by the last-named helper piece: max(F + a for the lead, F_k + s_k + a).
Handing out as named gains F - F_k for piece k, nothing for the last one named, so the gain is the spread of naming
times inside the front, not the front itself. Any time the lead spends naming is on the stock path too, so the fallback
becomes W + naming; to keep B1's guarantee the naming must be a line (seconds), and the gate charges it as sunk. (c)
needs files common to the pieces before they are named; (d) was measured: the fork holding the lead's context wrote first
no sooner (99 against 94 s, MEASUREMENTS section 6). Count 12a counts when held leads named each first-wave helper
against the job's start and F, and the generation time per brief; count 12b counts the share of a helper's reading
before its first write that the lead had read before the spawn (what a fork could skip) and that its siblings also read
(what a warm pool could read before naming).

**Choice and pass run.** (b). The pass run names every piece at F (least favourable) unless count 12a gives a counted
spread (section 6 says which). The naming cost: (p - 1) lines at the lead's counted output rate (count 12d), added to
the lead's path before its first piece and to T_stock. (c) and (d) carry no pass; printed beside: every helper's start
shortened by its counted sibling-shared share (c), and by its lead-shared share (d), as favourable bounds.

**Refuted if.** Count 12b's shared shares are large while the fork run showed no gain (then the start's cost is not
reading, and B2's mechanism is wrong); or the pass run's naming cost changes a job's commit.

## 3. B3. The check: per-piece prefix runs on a shared lane, the final run one full run

**Alternatives.** (a) As now: one check of length c, the job's summed test time (count 7: several runs), after the last
landing. (b) Zuul's dependent pipeline: each landing starts a run on the tip plus everything ahead of it ("Jobs for E:
merge changes A, B, C, D and E, then test", 09), so runs overlap the work and the last landing's run is the final check,
one full run long (c_run). (c) (b) with the final run split into the lane's K slots by test file. (d) (b) with only the
tests the last change reaches (Ekstazi: tests whose recorded files changed).

**Counts.** c per job (count 7). A full run per project (count 9: 3.1 s median, p90 58 s). c_run per job: the longest
full-suite command in that job's own transcript (count 12c; where the job ran none, c is kept, its least favourable
value). Shards: counted on one suite only (r57-0159: four files at once each 1.06 to 1.15 of their time alone; the
self-test file 221 s alone, 67 to 70 s as four shards; the suite 596 s, then 120 s); whether other repositories' files
are independent is not counted (r57-0403). Selection's share of tests reached: not counted.

**Choice.** (b) in the pass run. (c) printed beside at c_run · 1.15 / K (the one counted suite), no pass. (d) not used:
Ekstazi's end-to-end time was 9 % to 138 % of running all tests, every slowdown on suites under a minute, and it needs a
dependency map from an earlier run (the collection phase); held full runs are seconds (count 9), so its overhead
dominates here. Printed beside at the job's median single-test command (count 9's classifier) as the favourable bound.
Field: continuous integration gating (Zuul) and regression test selection; the assumption that fails is a queue of
independent authors: here the pieces are one job's, so a failure is a redo for a holder that is still alive.

**The lane as a shared resource.** K slots (4 here, r57-0159; another machine measures its own K the same way). Two
users: the final and per-piece runs, and the tests each session runs inside its piece. When a slot frees and landings
wait, the run starts on the newest waiting landing, which covers all waiting ahead of it (Zuul's prefix), so a landing
waits at most one run. A failing run that covered more than one piece costs one more run to tell which (least
favourable; Zuul re-tests those behind without the failed change). Inside a piece, the test share c/W of a session's
time is stretched by max(1, n/K) with n sessions working (least favourable: all test at once); at the counted shares
this is a few per cent (4-hour median: c/W = 0.6 %).

**Redo found earlier.** A piece's redo is released at the end of the run that covers it (not at landing + c) to its
holder, which is kept alive (tokens free), so it starts at once at rho · a (D67 unchanged otherwise).

**Refuted if.** Two runs at once on the lane slow each other beyond 1.15 here; a final run on the merged tip fails where
every per-piece run passed more often than q; or c_run understates the merged suite (a job's longest run was partial).

## 4. B4. Idle sessions: one order, the copy decided by helper A

**Alternatives.** (a) D69's take-back: a free session takes a piece whose helper is still starting and stops it. (b) A
copy: the free session does it too, the first to land is kept. (c) Split a running piece further (over-decomposition).

**Choice: one order for a free session.** 1. Its own released redo (preempts a copy it is running). 2. Another's
released redo, if it finishes sooner than the holder would. 3. An unstarted piece. 4. A copy, by helper A's rule, of
the piece with the latest predicted landing, if its own finish (now + â) is earlier. 5. Stay alive and idle (a redo then
costs no start). With tokens free, (a) becomes (b): stopping the starting helper saved only tokens. The predicted landing
of a piece still starting is spawn + E[s - e | s > e] + â from count 5's 1,955 starts, e its elapsed start: what a
session sees. The repaired simulation picks the take-back by the drawn ready time, which no session can see; the build
must use the conditional mean. How B and A meet: B fixes the order and the predicted landing; A decides when a copy of a
piece in work pays (its tail) and its redo rule (the criterion's least favourable: copies of one piece redone together).
Slots: first copies before second copies; a copy never takes a slot a first copy needs.

**(c) not in the pass run.** p is fixed by count 7 (files written); finer pieces and their extra reading are uncounted.
Printed beside: the same design with p doubled at no extra cost (cap 20 kept), the favourable bound only.

**Refuted if.** A copy lands later than its original more often than A's rule predicts, or an idle session's own redo
waits behind a copy.

## 5. The simulation spec (for helper C's build of check-speed.mjs)

Per held job (count 7's 558 rows: W, F, p, c), a = (W - F)/p; 2,000 replays per job, seeded. Each helper's start drawn
from count 5 (`t`, `wrote` true). q = 0.096 (count 2), rho = 0.52 (count 2b), CAP = 20 sessions with the lead, K = 4,
c_run from count 12c per job (c where the job ran no full run), naming cost per piece g = 0 in the pass run unless
count 12d gives the line's time (section 6), EPS 1e-9. Events in time order:
1. t = F + (p - 1)·g: the lead starts piece 1 of its stock path (order 1..p). Helper i (i = 1..min(p - 1, CAP - 1)),
   spawned at F + i·g (as named; pass run: all at F + (p - 1)·g if 12a gives no spread), reserves piece p + 1 - i,
   ready at spawn + s_i. Pieces beyond the cap stay unstarted.
2. A helper ready: works its piece for a·m, m = 1 + (c/W)·(max(1, n/K) - 1), n the sessions working. Finished: held
   (uncommitted) or landed (committed).
3. Uncommitted lead: works pieces in its order, each a·m, skipping none; never waits. If it finishes all: T = W
   (+ (p - 1)·g if the pass run carries a naming cost), paid counted, stop.
4. Gate (B1) at every event while uncommitted. On commit: held pieces not also done by the lead land now; a piece done by
   both keeps the first finished; from now every free session follows B4's order.
5. Landing: a lane item with fail ~ Bernoulli(q). Lane: when a slot is free and items wait, one run of c_run covers all
   waiting items. At its end: passing items validated; each failing item's redo (rho · a) released to its holder at the
   run's end, plus c_run if the run covered more than one item. A redo landing is a new item (a redo may fail again).
6. A copy (A's rule) and its original: the first finished lands, the other stops; their fail draw is shared (least
   favourable).
7. T = the end of the last run, when every piece is landed and validated and no redo waits; T = W if never committed.
   Paid: every session's start, work and idle time until the job ends (tokens free: idle helpers are kept), plus runs.

**The pass run:** the rules above, starts drawn, naming at F (or count 12a's counted spread, section 6), c_run as
counted, no shards, no selection, p as counted. **Printed beside, no pass:** the repaired design (D68, D69) under the
same drawn starts (the criterion's "before"); naming spread at its favourable value (each first-wave piece named at its
counted as-named share of F); the start shortened by the sibling-shared (warm pool) and lead-shared (fork) shares of
count 12b; the final run in K shards (c_run·1.15/K); selection (the job's median single test); p doubled; the start fixed
at 208 s; the true a told. **Each method's share (criterion 3):** the pass run with one method off at a time: eager start
off (D68's online start), the gate off (merge as landed, which shows what the gate protects), per-piece runs off (one
final check c after the last landing, redo at landing + c), idle copies off (take-back only), hand-out as named off.

## 6. Count 12 (B's counts from held transcripts; no run, no model)

Results: appended below when the count has run.

Run once (`measure/count12-path.mjs`, output `measure/out/count12-path.json`; field `cRun` is aligned with count 7's rows).
- **12a naming (44 jobs whose lead spawned 2+ first-wave writing helpers; one person's jobs).** Only 2 % named all in one
  burst. First-to-last naming gap: median 26 s (p90 71); mean saving per piece if each is handed out as named: median
  14 s (p90 33). The last spawn falls at a median 1.3 F (F ends at the first write of any thread). Time per brief inside
  a burst: median 1.0 s (9 bursts only, p90 20 s; an upper value, it includes thinking). So: the spread of naming inside
  the front is small; the pass run keeps every piece named at F (14 s a piece is the counted favourable value, printed
  beside); the naming cost g = 1.0 s a piece in the pass run, 20 s beside.
- **12b shared reading (671 writing helpers).** Read calls fill a median 10 % of a helper's time before its first write
  (mean 30 %). Reads of files the spawner had read before the spawn: median 0 % of that time (mean under 1 %; 10 % of read
  calls on average). Reads of files a sibling also read: half the read calls at the median, but a median 0 % of the time
  (mean 10 %, p90 60 %). So a fork can skip almost nothing, which agrees with the fork run (99 against 94 s), and a warm
  pool could take at most about a tenth of a start on average: printed beside as a 10 % shorter start, no pass. The
  start is mostly model time between calls, not reading: D69's "a start is mostly its part's reading" is not borne out
  by Read calls (shell and search calls were not attributed).
- **12c c_run (552 of 558 count-7 rows matched).** 91 jobs ran tests; 80 ran a full suite. c (summed) median 20.6 s
  (p90 211); the longest full run median 7.7 s (p90 112); full run over c median 0.6. Pass run: c_run = the longest full
  run where the job ran one, else c (11 jobs), 0 where no tests.
- Uncounted and taken at their least favourable values: naming spread (all at F), selection share (all tests), shard
  independence outside this repository (no split), finer pieces (p fixed), copies' redo (together, A).
