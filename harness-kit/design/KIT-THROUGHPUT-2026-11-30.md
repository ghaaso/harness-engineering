# Why the Harness Kit gives little speed-up, and how to fix it

30 November 2026. Standing: reasoned hypothesis. Built from the Mac evaluation as handed over (kit `8bc7d906`), the
Windows records (`harness-kit/RESULTS.md`, `harness-kit/parallel/SPEEDUPS.md`) and the library's round-3 research.
Nothing here has run; the Mac run traces were not available.

## 1. The answer

The kit gives no real speed-up for three reasons, heaviest first.

1. **The decision to go parallel sits with the model, at the moment it knows least about the work.** It never chose to
   (0 of 114 runs). On the bench's small jobs refusing was even right. The fault is that nothing takes the decision
   when a job is big enough.
2. **Each helper carries fixed costs**: starting, re-reading code the coordinator already read, its landing, and the
   coordinator waking to handle it. On the bench's units these are large next to the work; on the 40-second clinic job
   they were larger than the whole job (4 times the cost).
3. **The steps that must run one at a time are slow, wrong or need a person**: splitting is done by the expensive
   coordinator, landing rolled back every fix while other bugs still failed, and stash mix-ups and copies without
   packages needed cleaning by hand.

A single small fix cannot be sped up by helpers in any design: its serial part is the whole job. There the kit must
cost nothing extra and shorten the serial chain itself (find the files sooner, run the tests faster). The speed-up
lives in work that has parallel parts (multi-part jobs, features, backlogs), and the kit has to find and run those
without being asked.

## 2. Where the time goes

Solo: **T1 = understand + all units one after another + verify.**
Parallel, n helpers: **Tn = understand + split + (helper start + slowest unit) + n landings + coordinator wakes + verify.**

Going parallel gains (all units minus the slowest) and pays the split, the start, n landings and the wakes. Two of
those costs grow with n. So this is Amdahl's law plus overheads that grow with the number of workers: Gunther's
Universal Scalability Law,

    C(n) = n / (1 + a(n - 1) + b n(n - 1))

with `a` the share done one at a time (landing, the coordinator) and `b` the cross-talk between helpers (merge
conflicts, re-reading files another helper changed, stash collisions). With b above zero there is a peak at
n* = sqrt((1 - a) / b); past it, more helpers make the job slower. The Amdahl and Gustafson reading holds as far as it
goes: shrink the serial part (Amdahl), and give the system more work at once so the parallel part grows while the
fixed front stays the same (Gustafson). Two things add to it:

- **Overheads that grow with n** (b above): they decide how many helpers are worth running, and they are what made
  the small jobs dearer.
- **The token window.** When the usage limit binds, work per hour = the limit divided by tokens per accepted change.
  Then fewer tokens per change is speed-up. The 30 % from Sonnet helpers is throughput under a limit.

**Tokens and job size.** A long session re-reads its whole history on every turn (97 % of tokens are window re-reads,
t1-0500), so its cost grows faster than its length. k shorter sessions each re-read only their own history plus a
fixed base (56-60 K tokens for a fresh helper in this repository, hc1-0104; unknown on the Mac projects). Splitting
saves tokens once a job's history outgrows that base. This is why Twin-ai, the biggest job, was the only one cheaper
with helpers.

**The check sets the width once helpers run by themselves.** One check slot can feed (S + Z) / S helpers (c1-0300,
quoted), Z the time a helper works on a unit, S the check's time. With 20-minute units: the old 596-second suite feeds
3 helpers, the 120-second suite 11.

## 3. Where the kit loses, step by step

| Step | Kind | What the records show | Classical problem and its standard answer | What differs for model sessions |
|---|---|---|---|---|
| Deciding to go parallel | serial; today never taken | 0 of 114 unprompted; the rule text (K11) had no effect | A build system or task runtime decides from the dependency graph; the task never decides (make -j, task graphs) | The graph is not declared; it has to be inferred from the request and the code |
| Splitting the work | serial | The Opus coordinator reads code to split; on Windows, interfaces first raised ready units from 3 to 7 | Critical path and work-span: plan the graph, fix interfaces first so dependents start early | Each unit's files are not known in advance (w1-0331); a file-prediction model approximates them |
| Helper start | overhead per helper | Clinic job 4 times the cost; 56-60 K tokens fixed load per helper here | Task granularity: each task's work must be much larger than its start-up | Start-up is tens of seconds and tens of thousands of tokens; a unit's size is unknown until done, so it is estimated |
| Coordinator in the loop | grows with n | The coordinator implemented itself (K-6); each wake re-reads its window | Master-worker bottleneck: take the master off the data path; workers pull from a queue and push results | Nothing: a script can do the waiting |
| Landing | serial by nature | Full-suite landing undid every fix while other bugs failed (K-4); on Windows the suite went from 596 s to 120 s | Merge queue (Bors, Zuul, Uber's SubmitQueue): one order, affected tests, batches when changes wait, testing ahead | CI assumes a passing main line; these jobs start failing, so each landing is judged against the failures present before it |
| Isolation | cross-talk; needs a person | Stash crossing copies (K-3); copies without packages (K-5) | One environment per worker (CI runners with dependency caches) | Git keeps one stash for all worktrees of a repository |
| Ready work | caps the width | Windows build: 7 ready, then 2; 1.8 helpers on average over 547 minutes | Gustafson: more work at once. Brent: time at least work / n and at least the critical path | A session is fed one prompt at a time |
| Rules text | every session, every turn | +3,150 tokens on the first turn; 70 % of the extra on fixes, 85 % on questions | Pay for a feature only where it is used | None |
| Token window | binds over a long backlog | Sonnet helpers 30 % cheaper; Sonnet 0.15-0.5 of Opus per fresh token on the meter (r57-0175) | Rate-limited resource: throughput = rate / cost per item | The limit is shared with the owner's own use (a1-0400) |

## 4. The fixes, in order of gain per effort

**Group 1: safe to run unattended** (small changes, needed by everything after).

- **Stash:** refuse `git stash` in unit copies (the kit's hooks already refuse commands); a unit keeps work by
  committing to its own branch.
- **Landing judged against the start:** record the failing tests at the base revision; a landing passes if its own
  target tests pass and nothing fails that passed before. Run the affected test files at landing (the landing code
  already takes named files), the full suite once per batch.
- **Packages in copies:** when a copy is made, link the main copy's dependency folders (`node_modules`, `.venv`; Go's
  module cache is shared already) or run the project's set-up command once; a copy whose check cannot run gets no unit.
- **Rules text:** a session working alone gets one line pointing at the rules; the full rules go only where helpers
  are run; helpers get a short unit contract.

Expected: jobs done alone back near plain cost (the rules text was 70-85 % of the extra) and no cleaning by hand.

**Group 2: the decision leaves the model** (the core change).

- **Planner:** one Sonnet call with a fixed output: units, the files each will touch, dependencies, the test that
  proves each. Skipped when the input already is a list (failing tests, issues, a backlog file).
- **Computed rule:** split only when the estimated parallel work exceeds the helper overhead by a margin computed from
  measurement (the clinic job and Twin-ai bracket it). Width = the smallest of ready units, check capacity
  (S + Z) / S per slot, token budget and the app's limit; the kit's decision rule v2 already computes widths this way
  (r57-0414).
- **Dispatcher:** a script, not a model, starts each unit as a headless session in its own copy on the model its kind
  routes to, lands it through the queue, and wakes a model only on a failure. The coordinator's window stays small, so
  the hand-over problem mostly goes away.
- **Trigger:** a prompt hook runs the planner when a request may have parts. If it splits, the units run and the
  session reports on them; if not, the session works alone as today. The user types the request once.

The kit already has the copies, the landing, the queue, the width rule and the model routes; the new parts are the
planner call and the loop. The handoff's precedents use the same parts: own copies and a merge queue (Gas Town), waves
under usage limits (Claude Overnight).

**Group 3: raise the ceilings once helpers run by themselves.**

- **Shorter check at landing:** only the tests the change touches (Ekstazi: 32 % shorter on average, 54 % on long
  suites, c1-0403); the record's order is shorten first, then batch, then test ahead.
- **Batch landings when they queue** (c1-0311); test ahead only if queues persist.
- **Predicted files in each brief** (the file-prediction model): cuts each helper's start and the search in a single
  session. This shrinks the serial part of single tasks too, the one way a small fix gets faster.

## 5. The central decision: where the choice to go parallel lives

| Option | Strength | Weakness |
|---|---|---|
| A. Leave it to the model, with stronger rules or reminders | Cheap; nothing new to build | 0 of 114 with the rule in place; the model decides before it knows the work's shape, and on small jobs it is right to refuse |
| B. A hook runs a cheap planner on each request and tells the session to split | The decision uses the work's shape; little to build | The session still has to act on it and still coordinates (it implemented itself, K-6) |
| C. A script runs the units; a model plans once and works units; a coordinator model wakes only on failures | Decision is computed, the coordinator leaves the critical path, no manual prompting | A new program, though most of its parts exist |

**Choice: C, started the way B starts it.** It follows because the measured faults (no delegation, the coordinator
implementing, its wakes, the untested hand-over) all sit in the coordinator model; C removes it from the loop instead
of instructing it.

## 6. What would show this wrong

- After group 1, jobs done alone still cost clearly more than plain: the extra is not the rules text but a change in
  behaviour.
- On a backlog, units are ready but fewer helpers run than the rule allowed: the planner or the trigger is the
  bottleneck, not the work.
- Speed-up falls as helpers are added before the check or token limits bind: cross-talk (b) is larger than expected;
  measure a and b and set the width at n*.
- Kit helpers on the same model as plain helpers are still clearly cheaper: the saving is in the split or the landing,
  not the model route.

The measurement after building (needs the owner's approval and a cap): a backlog of mixed tasks on the four Mac
projects, plain one by one against the kit's dispatcher; accepted changes per hour, tokens per accepted change, minutes
waiting on landings and on dependencies, manual interventions; widths 1, 2, 4 and 8 to fit a and b.

## 7. Revision of 1 December: decisions by algorithm, not by a model

The owner's point: a model must not decide at run time how wide to go or what runs. Agreed, and it replaces the
planner call of group 2. Every decision that steers the run (whether to split, width, order, start, landing accepted
or not, retry or stop, model route) is a deterministic algorithm: same answer every time, testable, no tokens. The
record supports it: 35 % of the build units' done claims were contradicted by a later check (t7-0100), and the build's
plan priced it at under half of what it cost (r57-0170), so a model's own sizes and claims are poor inputs to a rule.

The line between the two:

- **Work that arrives as a list** (failing tests, issues, a backlog): no model at all. Each item is a unit; which units
  may run together comes from the code: the files each test exercises, the import graph, the files that changed
  together in the history (the file-prediction model; a trained model is deterministic at run time).
- **Work that arrives as free text:** the model proposes the parts, as it does anyway when it plans; the algorithm
  checks the proposal (files exist, each part has a test), computes overlaps itself and decides the rest.
- **The model stays where its mistakes are caught:** writing the code, judged by the tests.

Deterministic is not the same as correct: a size estimate or a file prediction can be wrong. Wrong guesses are made
cheap by running optimistically, checking at landing and falling back to one session when unsure.

Algorithm families, from standing knowledge, to be read from teaching material before the design: granularity cutoffs
and work stealing in task-parallel runtimes (whether to split), the decision rule v2 and the scalability law (width),
list scheduling with critical path first and backfilling (order), conflict graphs and optimistic concurrency (which
units run together), merge queues with test selection and batching (landing), statistics over the kit's own logs
(sizes). The record book already covers width, the check, writers and token windows; new to research: whether to
split, units and conflicts derived from the code, sizes from history.

## 8. Research plan (1 December), built on the owner's two principles

The owner's words, 1 December: "Dijkstra's algorithm, although expensive and long to run, is never wrong when
computing the shortest path if the inputs are correct. So if that's the same case you're talking about the inputs being
correct into the algorithm, we have to work on those inputs so that they're as good as possible. And the second part,
you're right. The wrong guesses should be cheap, and we should be able to revert back to the previous state such that
we can correct those wrong guesses instead of going through a whole session and finding out later that is the most
expensive wrong part."

**Principle 1: a proven algorithm on good inputs.** The inputs fall in two kinds.

- **Facts**, which can be exact: the list of failing tests or issues, which files each test runs (one coverage run),
  the import graph, the check's time, a helper's start cost, the token window's state, the app's limit. Work: make
  each exact and check it at the boundary, so the algorithm never runs on a malformed input.
- **Forecasts**, which cannot be exact before the work is done: the files a unit will change, how long and how many
  tokens it will take. Work: measure each forecast's error, and choose algorithms that are near the best when the
  forecast is right and stay within a proven bound when it is wrong ("algorithms with predictions"). The record warns
  that a better forecast alone is not enough: in Tsafrir's replays, more accurate length predictions made waiting much
  worse until the scheduler corrected for underestimates (a1-0338). The algorithm is chosen together with the error of
  its inputs, and the direction of the error (under or over) is part of it.

**Principle 2: wrong guesses cheap, caught early, undone.** The cost of a wrong guess is the work done between the
guess and the moment it is caught. Questions: check for overlap while units work or only at landing (eager or lazy
detection); how often a unit saves a point to return to (the checkpoint interval, from the cost of a save and how
often guesses fail); on a conflict, abort and redo or wait (Agrawal, Carey and Livny, r57-0312: blocking beat restart
at medium to high load); a stop when a unit runs well past its forecast (stragglers, a1-0346); every unit on its own
branch so undoing is free, landings in one order with undo (r57-0415).

**Three questions, the teaching material first, each source read in full by the session that designs.**

| Question | Sources (open copies; size) | Already in the record book |
|---|---|---|
| 1. Whether to split, and how wide when sizes are forecasts | CMU 15-418 lecture 7, work distribution and scheduling (1.4 MB); CMU 15-210 slides, scheduling (0.75 MB); Mitzenmacher and Vassilvitskii, "Algorithms with Predictions", textbook chapter (0.59 MB); Kumar, Purohit and Svitkina, ski rental and non-clairvoyant scheduling with predictions (0.42 MB) | Work stealing bounds (x05-0303); width rule v2 (r57-0414); size forecasts from history (a1-0337 to a1-0340) |
| 2. Which units may run together, from the code | Owhadi-Kareshk, Nadi and Rubin, predicting merge conflicts (0.58 MB); the TAITI_r paper, conflict risk from the files acceptance tests touch (3.7 MB) | Co-change results (r58-0300); test selection (c1-0403); writers (w1-0400 to w1-0407) |
| 3. Making wrong guesses cheap | CMU 15-418 lecture 18, transactional memory: eager and lazy detection (15.3 MB, mostly pictures); CMU 15-445 lectures 17 and 19, concurrency control and optimistic control (2.0 and 1.8 MB); Benoit and others, "Checkpointing a la Young/Daly: an overview" (0.80 MB) | Blocking against restart (r57-0312); Time Warp (x05-0336); speculative copies (a1-0345, a1-0346); checkpoints (v2-0426) |

Ten files, about 27 MB. Sizes from history need no new reading.

**What comes out:** for each decision, the algorithm, its proof or bound, each input marked fact or forecast with the
forecast's error and how it is measured, the cost of a wrong guess and where it is caught; then the written hypothesis
with the alternatives, their strengths and weaknesses, why the choice follows and what would refute it, shown to the
owner before anything is built. The mechanisms read are saved as records.

**Who and what it costs:** one fresh Opus session reads all ten itself and designs, starting from this file; nothing
is read through helpers. About 130 K tokens of text; about 65 calls with the window growing to about 200 K gives about
10 M tokens; cap 12 M.
