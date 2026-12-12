# The Harness Kit's decision layer: the algorithms that steer a run

1 December 2026. Standing: reasoned hypothesis; nothing built or run. Written by the research session that read the
ten approved sources itself, in full (ruling r58-0042, cap 12 M), on top of
`docs/program/hypotheses/KIT-THROUGHPUT-2026-11-30.md` (sections 1 to 8) and the records named in each decision.
Not reached by a graph of thoughts: one session derived the decisions in dependency order from the sources and the
records; no thought records were kept and no refuter has read it.

Sources are cited by number (list in section 6) and page; slide decks by the slide number printed on the slide.

## 1. The answer

Every decision that steers a run can be a deterministic rule, and each has a proven bound or an exact check behind it.
The common shape: **a fact triggers the action; a forecast only moves the trigger; the loss from a wrong forecast is
bounded by a factor that is known in advance; every forecast is overridden by a fact as soon as the work exists.**

| decision | rule | what makes a wrong guess cheap |
|---|---|---|
| D1 split | rent-or-buy with a forecast: work alone; split the rest after a computed amount of solo work, earlier when the size forecast says big | cost at most (1 + 1/λ) times the best whatever the forecast; jobs below the trigger cost exactly the solo cost |
| D2 width | decision rule v2: the smallest width over every resource, recomputed at each start and finish, plus the job's parallelism W/D | the check's queue is a fact seen at the next event |
| D3 order | greedy list scheduling, longest critical path first, ties by unit id | every greedy order is within 2 of the lower bound, so a wrong size forecast cannot break the guarantee |
| D4 run together | hard edges from facts only (dependencies, failing tests with the same root frame merged into one unit); predicted overlap only ranks | the forecast never blocks; D5 catches what it misses |
| D5 detect | write clashes found exactly at every save point (`git merge-tree` per pair), read clashes at landing; the later unit pauses at its save point and rebases | a missed clash costs at most one save-point interval |
| D6 save points | a hook commits each unit's branch at every turn that changed files; landings in one order, undone by revert | saving costs seconds and no tokens, so Young/Daly says save as often as there is a coherent state |
| D7 stop | check-ins at doubling budgets; stop only when both the failure output and the code are unchanged since the last check-in; one fresh retry on the next route, then hand back | waste at most twice the budget at which it stops; the number of check-ins grows with the log of the forecast error |
| D8 accept | the unit's target tests pass and no selected test that passed at the main line now fails; full suite once per batch, bisect and revert | judged against the failures present at the base, never a green suite |

The model stays in three places, each checked by a fact: it proposes the parts of a free-text request (checked by the
plan validator), it does the work of a unit and it resolves rebase conflicts (both checked by the landing tests).

**Why this gives speed-up broadly and not in narrow cases.** Small jobs pay nothing: below the split trigger they run
exactly as one session. Large jobs get a split whose cost is bounded relative to the best possible (D1), a schedule
within a factor of 2 of the lower bound (D3), and serial steps that no longer pass through a model: the split is a rule,
the landing judges against the start, clean-up and undo are git operations. What no design can do (section 2 of the
analysis): speed up a job whose serial part is the whole job. There the layer must cost nothing extra, and it does.

**How sure.** The bounds are proven in the sources or derived here from their arguments (marked so), under the
assumptions stated with each. Which assumptions hold for model sessions is the open part: the measurements in section 4
set every constant. The weakest input is the forecast of which files a unit will change: before the work it barely
separates risky pairs (D4), so the design never lets it block a unit.

## 2. The graph of decisions

The structure: a job is a set of units with dependencies (a DAG). A run places the units on workers (sessions, each in
its own copy) and passes each through one serial check (the landing). With W the total work, D the longest chain, k
units and S the check's time per landing: a run with n workers takes at least max(W/n, D, kS) plus the overheads of
starting and landing. Each unit is an optimistic transaction on the repository: its copy is a private workspace, its
landing is validation then write, one at a time (09 slides 9, 10, 24).

Dependencies between the decisions (a decision uses what the ones before it fix):

- D8 (what "accepted" means) fixes the check time S and the cost of a wrong landing.
- D6 (save points and undo) fixes the cost of any rollback.
- D5 (detection) uses D6: a missed overlap costs one save-point interval.
- D4 (run together) can rank instead of block because D5 and D8 catch what it misses.
- D2 (width) uses S from D8 and the ready set after D4.
- D3 (order) works inside D2's width.
- D1 (split) uses the overhead b (starts, landings at S, the plan) and the width p from D2.
- D7 (stop) uses D6's save points and the size forecast of D1 and D3.

The decisions are listed below in the brief's order, D1 to D8. Each block gives: the algorithm and its bound with the
assumptions the bound needs; each input marked fact or forecast, with the forecast's error, its direction and how the
error is measured; the cost of a wrong guess and where it is caught; the alternatives; the choice and why; what it rests
on; what would refute it.

### D1. Whether to split

**Depends on.** D8 (landing time S), D6 (undo is cheap), D2 (the width p granted now).

**Algorithm and bound.** Splitting is a rent-or-buy decision (04 p2: rent-or-buy "arise whenever one needs to decide
between a cheap short-term solution ... and an expensive long-term one"). Working alone is renting: every unit of work
is paid in full. Splitting is buying: a fixed cost b (the planning call if the request is free text, helper starts,
the extra landings, the dispatcher's handling) after which the remaining work runs faster. Let δ be the share of the
remaining time a split saves; with p workers and parallelism W/D, δ = 1 - max(1/p, D/W) (15-210's bound, 02 slides
24-28). Splitting at once beats working alone exactly when the job's size x exceeds x* = b/δ.

- Without a forecast (λ = 1): work alone; if the job is not done after x* of solo work, split what remains. Derived here
  from the break-even argument (03 p2; 04 p2): a job with x <= x* costs x, the best possible; a larger one costs
  x* + b + (x - x*)/p against the best b + x/p, a ratio of 1 + b/(b + x/p), always below 2.
- With a size forecast X: if X >= x*, split after λx* of solo work; otherwise after x*/λ. The same case analysis as
  Theorem 2.2 of 04 (p3-4), redone here for the discounted rent: at most (1 + λ) times the best when the forecast is
  on the right side of x*, and at most (1 + 1/λ) times the best whatever the forecast.
- Inside a split, workers pull units from a queue (dynamic assignment when task times are unpredictable, 01 slide 9),
  taking the largest remaining piece first (01 slide 45: a "larger" piece amortises the cost of taking it). With j
  workers running and Q forecast work still queued, worker j + 1 is started only while Q > j(j + 1)s, s the start cost:
  one more worker saves about Q/j - Q/(j + 1) and costs s (the granularity cutoff of 01 slide 28, "overhead of spawn
  trumps benefits"). A queued unit that outlives its forecast has its forecast raised (a1-0340), so Q never sits below
  what the run already shows.
- Currency: while no token window binds (the window's price in decision rule v2 is zero, r57-0414), sizes and b are in
  time. When a window binds, tokens per accepted change are the throughput, and the same rule runs in tokens: b is the
  helpers' fixed loads plus the plan; the solo session's rent rises as it runs, because each call re-reads its whole
  window (97 % of tokens are re-reads in the transcripts of two other repositories, t1-0108). The rent paid so far is a
  fact (the session's meter).

Assumptions of the bound: the remainder after the split saves the share δ (measured, not assumed: see M3); b is the
same whenever the split happens; the units of the remainder can be handed out at that moment (true for a list; for free
text, the plan exists from the start, below). It is not a bound on wall time including the check's queue; D2 keeps the
check below saturation.

**Inputs.**
- b: fact. The start time and fixed tokens of a helper on this machine and repository (59,000 tokens at a helper's
  first call here, hc1-0104), the check time S per landing (D8), the planning call's tokens. Measured as running means
  from the kit's log; its error moves x* but does not touch the ratio bound.
- p: fact, the width D2 grants at that moment. W/D: forecast (D3).
- Solo work done so far: fact (clock and meter).
- X: forecast, the sum of the units' size forecasts, each the mean of the last two finished units of the same kind and
  repository (a1-0340, Tsafrir). None on a new repository. Error |X - x| per job, logged with its sign: an
  under-forecast splits late, an over-forecast splits early on a small job; both are inside 1 + 1/λ.
- λ: computed, not chosen. λ = 1 until the log holds forecast errors for this repository; then the λ that minimises
  the bound averaged over the logged jobs (a one-variable computation on measurements, not a sweep of forms).

**Wrong guess and where caught.** The split moment is an event triggered by the clock, so a wrong size forecast is
caught at x*/λ of solo work at the latest, not at the end of a session (the owner's second principle). Its cost is
inside the ratio above.

**Alternatives.**
- A. The model decides (today). Never split in 0 of 114 runs; ruled out by the owner (analysis section 7).
- B. Split iff the forecast says big (Algorithm 1 of 04, p3). Best when the forecast is right; "its competitive ratio
  can be unbounded" when it says small and the job is large; when it says big and the job is tiny, b is paid for
  nothing (the clinic job: 4 times the cost).
- C. Always split. Unbounded relative cost on small jobs.
- D. Never split. Loses up to a factor p on large jobs.
- E. Randomised rent-or-buy (Algorithm 3 of 04, better ratios). Same input, different action: not deterministic.
- F. Start p workers at once and let them steal work. Good balance, but pays p starts on every job, tiny ones included.

**Ruled out.** A by the owner's ruling; B by 04 p3 ("if the predictions are used naively, one cannot ensure
robustness", p2) and the clinic job; C and D by the same arithmetic; E by the demand for deterministic decisions;
F by the fixed load per helper (hc1-0104) on small jobs.

**Choice.** The rent-or-buy rule with a forecast, λ computed from the log, workers added inside a split while
Q > j(j + 1)s.

**Why.** It is the only alternative with a bound when the forecast is wrong and no cost on jobs below the trigger. The
action rests on facts (solo work done, measured b, granted p); the forecast only moves the moment. On a repository the
kit has never seen it runs with λ = 1, the forecast-free break-even rule, whose bound needs no history.

**Rests on.** 04 p2-4 (Algorithms 1 and 2, Theorem 2.2); 03 p2-3 (ski rental, consistency and robustness); 01 slides 9,
12-13, 28, 45; 02 slides 24-28; hc1-0104; t1-0108; a1-0340; r57-0414; analysis section 2.

**Refuted if.** On a logged backlog, jobs below the trigger cost more than solo (the overhead sits somewhere the model
of b misses); or the measured δ of splits is far below 1 - max(1/p, D/W) (units are less independent than the plan
says: then x* comes from the measured δ, M3); or split jobs cost more than (1 + 1/λ) times the better of the two
measured options.

### D2. How wide

**Depends on.** D8 (S), D4 (the ready set), D1 (the marginal-worker test).

**Algorithm and bound.** Decision rule v2 (r57-0414, decided r57-0841): at every start and finish, run at the smallest
width over memory, processor, ready units, the check, each token window and the parent's window. The check's term is
c(S + Z)/S for c check slots and Z a unit's working time: past (S + Z)/S workers per slot, queueing is certain
(c1-0300, Denning and Buzen, quoted). Two terms are added here: the job's parallelism, the ceiling of W/D ("how many
processors can be usefully utilized", 02 slide 28), and D1's marginal-worker test. Bound: at any width n a greedy
schedule finishes within W/n + D (02 slide 24); the minimum keeps every resource below its saturation point. Once the
contention a and the cross-talk b of the scalability law are measured per repository (analysis section 2), its peak
n* = sqrt((1 - a)/b) becomes one more term.

**Inputs.** Ready units: fact. Memory and processor per worker: fact (measured). S: fact (D8). Z: forecast, logged
against actual; an over-forecast of Z sets the width above the check's saturation, which shows as a queue at the
check, a fact, at the next event. Window state: fact (usage reading). W/D: forecast (D3).

**Wrong guess and where caught.** Too wide: landings queue, more overlaps, fixed loads paid by workers that soon idle.
Too narrow: speed lost. Both are corrected at the next start or finish, so a wrong width lasts at most one unit.

**Alternatives.** A fixed width (simple; wrong at both ends); the scalability law's n* alone (needs a and b, unknown on
a new repository); queue feedback alone (start when the check is idle: it is the check term and misses memory and
windows); the model (ruled out).

**Ruled out.** Fixed width by the clinic job and the backlog record (1.8 helpers on average over 547 minutes, analysis
section 3); n* alone by its missing inputs on a new repository; queue feedback alone by the other resources that bind.

**Choice.** Decision rule v2 as decided, plus the W/D term and D1's marginal test.

**Why.** Each term is a resource that can bind; the minimum is the one rule that never pushes any of them past
saturation. Only Z and W/D are forecasts, and both are overridden by the observed queue and the finishes.

**Rests on.** r57-0414; r57-0841; c1-0300; 02 slides 24-28; analysis section 2.

**Refuted if.** At the computed width the check's queue still grows (S or Z mismeasured); or speed-up falls as width
rises before any computed term binds (cross-talk larger than assumed: add n* from measured a and b).

### D3. In what order

**Depends on.** D2 (the width), D4 (which ready units may start).

**Algorithm and bound.** Greedy list scheduling on the DAG: whenever a worker is free and a unit is ready, one starts
(02 slide 17: greedy places min(ready, workers) each round). Any greedy schedule takes at most W/p + D rounds (02 slide
24), "within a factor of 2 of the lower bound" (slide 25). Among ready units the longest remaining critical path goes
first; for independent units that is longest first (01 slide 16: "Schedule long tasks first", which "Requires some
knowledge of workload"); ties go by unit id, so the same input gives the same order. Where a unit needs a share of
something not free now (a window share, memory), the oldest such unit holds a reservation and shorter units that cannot
delay it backfill, with forecasts raised when outlived (a1-0406; EASY++, a1-0337). Across several jobs in a backlog
(objective: mean wait, not one job's length) the order is shortest predicted job first (03 p8-11) with the same
reservation for the oldest (r57-0416), which keeps a long job from waiting forever.

The key property: the factor-2 guarantee holds for every greedy order. A wrong size forecast can only make the order
worse inside that guarantee; forecasts move the result toward the lower bound, never past the bound. Assumptions: the
DAG is right; no unit is redone (redo adds to W, and the bound then holds on the larger W); per-unit overheads are
counted in W; units are not preempted.

**Inputs.** Dependencies: fact for lists (none, unless a unit's target test needs another's change, which D4 merges);
for free text, the plan's dependencies, a forecast checked to be acyclic. Sizes: forecast (D1's predictor); an
under-forecast of a long unit starts it late, the "slop" at end of computation of 01 slide 16.

**Wrong guess and where caught.** A long unit started late lengthens the job by at most its own length; it is seen when
it outlives its forecast (D7), and the bound holds regardless. The record's warning stands for backfilling: system
forecasts without correction made waits 454 % worse in Tsafrir's replays (a1-0338), so outlived forecasts are always
raised.

**Alternatives.** First come, first served (greedy, so the bound holds; ignores the long pole); shortest first
(minimises mean wait, lengthens a single job); the model (ruled out).

**Ruled out.** Shortest first within a job by its objective (one job's length); first come, first served only on
grounds of being weaker where forecasts carry information.

**Choice.** Longest critical path first, ties by id, reservation and backfilling for scarce shares; across jobs,
shortest predicted first with the oldest reserved.

**Why.** It keeps the greedy bound, is deterministic, and uses the forecast only where it can help.

**Rests on.** 02 slides 17-28; 01 slides 14-16; 03 p8-11; a1-0337, a1-0338, a1-0340, a1-0406; r57-0416.

**Refuted if.** Logged jobs run no shorter with longest-path-first than with first come, first served (the forecast
carries too little: then use first come, first served, which is simpler to reason about).

### D4. Which units may run together

**Depends on.** D5 and D8 (they catch what this decision misses), D3 (it supplies the candidates).

**The structure.** Two operations conflict when they are by different units, on the same object, and one is a write
(08 slide 30). Write sets are not known before the work (ordering by them needs them in advance, or a reconnaissance
pass and a restart if they change, w1-0331), so they are forecasts; once the work exists they are exact (the unit's
branch diff). Correctness beyond write sets (a unit that reads what another changes) is checked
only by tests: a database's checker does not "understand the meanings of the operations or the data" (08 slide 43),
and test-based interfaces also flag conflicts in files outside them, through dependence (06 p24).

**Algorithm.** Two layers.
- Hard edges, from facts only. (1) Declared dependencies (D3's DAG). (2) Failing tests whose failure output at the base
  revision has the same deepest frame in the project's own code become one unit, not two: they will most likely be
  fixed by one change, and run apart they collide and duplicate work (the pattern behind K-4). The frame is read from
  the failure output, a fact. This rule is reasoned here, not taken from a source; M9 measures it.
- Soft ranking, from forecasts. Each unit's predicted write set P(u) comes from the file-prediction model, scored over
  C(u), the files its target tests execute at the base (a fact from one coverage run), with import and co-change
  neighbours (r58-0300). The risk of starting u beside the running units R is the sum over v in R of |P(u) ∩ P(v)|
  (06 p28: rank by "the sum of the size of its intersection values related to each ongoing task"). When D3 offers
  several ready units, one with no predicted overlap is taken before one with overlap. A unit with overlap starts only
  if no overlap-free ready unit exists and the chance of a clash times its redo tokens is below the cost of waiting
  (w1-0403's per-pair rule), the chance being the clash rate the kit has logged at that intersection size.
- Hot files (lock files, registries, changelogs: files most commits touch, a fact from git history) never count as
  overlap; their edits are reshaped to apply at landing (w1-0400: one entry per unit applied at landing, lock files
  regenerated). In 06, 37.6 % of the risky pairs shared only files outside the tests' reach, such as configuration
  (p20, Table 4).

**Why the forecast ranks and never blocks.** In 06 (p20, Tables 3 and 4), 58.4 % of concurrent task pairs changed a
common file; the test-based predictor at its best setting flagged 96.70 % of pairs with precision 0.59 and recall 0.98.
Computed from those tables: the flagged pairs are risky at about the base rate (0.59 against 0.584), and the roughly
210 unflagged pairs are risky at about 35 %. As a gate it would serialise nearly everything for little information.
The history-based predictor is more precise (0.75) but misses most risky pairs (recall 0.46, p26 Table 10). In 05 the
one strong signal, the number of files changed by both branches ("If the value of this feature is zero, no conflict
can occur", p5; importance 0.93-0.98, p8) is a fact only after the work. So the shape is the learned Bloom filter of
03 (p5): the forecast is a pre-filter, and an exact check behind it lets no false negative through (here D5 and D8).

**Inputs.** Dependencies: fact (lists) or validated forecast (plans). Failure frames: fact. C(u): fact, with misses
where code is reached dynamically (error direction: under). Import graph: fact for static imports, misses dynamic ones
(under). P(u): forecast; its error is the recall and precision of predicted against changed files per unit, logged at
every landing; under-prediction is the dangerous direction, bounded by D5. Clash rate by intersection size: measured.
Hot files: fact.

**Wrong guess and where caught.** A missed overlap with a textual clash is found at the next save point (D5) and costs
the later unit's work since its save point before the clashing file. A missed semantic clash is found at landing (D8)
and costs that unit's redo after the rebase. A false overlap holds a unit back: no cost when another overlap-free
ready unit takes the worker; otherwise at most the shorter unit's length in time, and no tokens.

**Alternatives.** Run everything together and detect late (optimistic control, which "works well when the number of
conflicts is low", 09 slide 25); a hard gate on predicted overlap (06's high-recall setting); file claims taken in
advance (need write sets in advance, w1-0331); claims below the file (w1-0402, its grain unmeasured); one owner per
file (no default owner, r57-0415).

**Ruled out.** The hard gate by 06's tables above; advance claims by w1-0331; per-file owners by r57-0415; pure late
detection because the duplicate-fix case (K-4) and hot files are cheap to remove before the work.

**Choice.** Hard edges from facts; ranking by predicted overlap; the per-pair product only when no overlap-free unit is
ready; hot files reshaped; exact detection behind it.

**Why.** The asymmetry is ours, not 06's: there a false positive only delays a developer, here it removes parallelism
when ready units are few, while a false negative costs a bounded redo because D5 checks exactly and cheaply.

**Rests on.** 08 slides 30, 43; 06 p3, p20, p24, p26, p28; 05 p5, p8; 03 p5; w1-0331, w1-0400, w1-0402, w1-0403;
r57-0415; r58-0300.

**Refuted if.** Logged clashes between units the ranking placed together cost more redo tokens than the parallelism
gained (the product rule then tightens by itself as the clash rate is measured; if it does not, the gate must be
harder); or failing tests that share a deepest frame are mostly fixed by different changes (M9).

### D5. When to detect a clash, and on a clash whether to abort or wait

**Depends on.** D6 (save points), D8 (the lazy backstop).

**Algorithm.** Write clashes are detected eagerly, read clashes lazily: "Several STM systems use optimistic for reads
and pessimistic for writes" (07 slide 42).
- At each save point of a unit (D6), the dispatcher intersects its changed files (git, exact) with those of every
  running unit and of every unit landed since its base (forward and backward validation, 09 slide 14). For each shared
  file it asks git for a trial three-way merge of the two branches (`git merge-tree`), which reports textual clashes
  exactly. At 16 units there are at most 120 pairs, each a few milliseconds. The cost that makes 05 predict instead of
  merging every pair ("constantly pulling and merging a large number of branch combinations can quickly get
  prohibitively expensive", p1) does not arise at this scale.
- On a textual clash, the unit earlier in the landing order goes on: "On a conflict, give priority to committing
  transaction" (07 slide 42); landing order by start time, older first, so no cycle of waits can form (wait-die,
  r57-0415). The later unit is paused at its last save point before it first changed the clashing file (git log gives
  that point exactly) and gives up its worker. When the earlier unit has landed, the later one is rebased and resumes,
  as the same session resumed or a fresh session from the save point with a short brief, whichever the measured resume
  costs say is cheaper (M5). After the rebase its target tests run first; if they already pass (the earlier unit fixed
  the same fault), the later unit closes with no redo.
- A shared file without a textual clash needs no action; the landing check (D8) judges it.
- Read clashes (a unit relied on what another changed) are caught at landing by running the tests on the state the unit
  lands on: re-executing at commit "to see whether they produce a different result" (09 slide 29).

**Why pause and not abort.** Agrawal, Carey and Livny (r57-0312): blocking beat restart at medium to high resource use;
restart won only at low use with many transactions. Our scarce resource is tokens, and a restart spends them again. A
paused unit costs its resume only, and its worker goes to another unit, so the wait costs time on that unit alone.
Abort and redo remain for the case where the rebase cannot be resolved: the unit restarts from its save point on the
new base.

**Why eager for writes.** The cost of a wrong guess is the work between the guess and its detection (the owner's second
principle; 07 slide 40: "might as well do it now to avoid wasted work"; slide 44: eager detection can "undo less work,
turn some aborts to stalls"). The weaknesses slide 44 lists for eager detection in hardware (no forward-progress
guarantee, fine-grained checks, detection on the critical path) do not carry over: the check runs at save points beside
the units, not inside them, and priority by landing order guarantees the oldest unit progresses.

**Inputs.** Changed files and textual clashes: facts at each save point. Landing order: fact. Resume costs: measured
(M5).

**Wrong guess and where caught.** A textual clash that arises between save points is caught at the next one: at most one
interval of the later unit (D6). A semantic clash is caught at landing: the later unit's redo after the rebase.

**Alternatives.** Late only (today's kit: detection at landing; "Aborts are more wasteful ... because they only occur
after a txn has already executed", 09 slide 25); eager at every write (a hook on each edit: the finest, but most
shared files merge cleanly: 8.12 % of merges conflicted in 05's data, p6); always abort on a clash (spends tokens
again, r57-0312); always wait without the post-rebase test run (misses the duplicate-fix case).

**Ruled out.** Late only by the cost of wasted units; per-write checks as cost without matching gain; always-abort by
r57-0312; waiting without the test run by K-4.

**Choice.** Exact write-clash detection at every save point, pause and rebase the later unit, read clashes at landing.

**Why.** It turns the forecast's misses (D4) into a bounded loss using only facts git already has.

**Rests on.** 07 slides 38-44; 09 slides 14, 25, 29; 05 p1, p6; r57-0312; r57-0415.

**Refuted if.** Measured resume costs exceed the redo they save (then abort and redo from the save point); or textual
clashes are rare and semantic ones dominate (the check stays, being cheap, but the gain comes from D8, not D5).

### D6. Save points inside a unit, and undo

**Depends on.** Nothing above; D5, D7 and D8 use it.

**Algorithm.** Each unit works in its own copy on its own branch: lazy versioning, whose abort is fast ("just clear
log") with "no fault tolerance issues" (07 slide 38); 08's strawman (slide 7: copy, change the copy, replace on
success, "If the txn fails, just remove the dirty copy") and shadow paging (slide 15) made cheap by git. A hook commits
the unit's changes to its branch at the end of every turn that changed files: no model tokens, seconds of time. Undo of
a unit resets its branch to a chosen save point. Landings go to the main line one at a time (serial commits, 09 slide
24), each as one commit; undo of a landing is a revert commit, found by bisecting a batch whose full-suite run failed
(D8). `git stash` is refused in unit copies (one stash serves every worktree of a repository: fault K-3).

**Bound.** The Young/Daly period is about the square root of 2μC (10 p2), μ the mean time between failures and C the
cost of a save. A commit by a hook costs seconds and no tokens, so the period goes toward zero: "one should checkpoint
all the time if checkpointing is free!" (10 p4). The spacing is then set by when the state is coherent (a turn's end),
not by cost. Two assumptions of Young/Daly fail for model sessions, and the design handles each: failures are not seen
at once but at a check, like silent errors (10 section 5: a checkpoint taken after an undetected error "is corrupted
and cannot be used to restore the application", p7; the remedy is "a verification just before taking each
checkpoint", p8); and recovery is not a fixed cost, because the model's context must be rebuilt (v2-0426). So a save
point is marked verified when the D5 check (and, where cheap, the unit's target tests) ran at it; undo goes to the last
verified point, or for a textual clash to the last point before the file was first touched, which git log gives exactly
and which Young/Daly's model has no way to know.

**Inputs.** Save points and their files: facts. Rollback triggers: facts (D5, D7, D8). Resume cost R: measured (M5).

**Wrong guess and where caught.** Not a guess itself; it bounds the others: a rollback costs the work since the save
point plus R.

**Alternatives.** No save points (any rollback loses the whole unit: today); commits chosen by the model (not
deterministic; sessions forget); a commit per tool call (finer, noisier, same cost; acceptable, turn ends chosen for a
coherent state); the stash (K-3).

**Ruled out.** No save points by the owner's second principle; model-chosen commits by determinism; the stash by K-3.

**Choice.** A hook-made commit at each turn end that changed files; verified marks; reset for a unit, revert for a
landing.

**Why.** Saving is free here, so the only question Young/Daly leaves is where to resume, and git answers it exactly.

**Rests on.** 07 slide 38; 08 slides 7, 15; 09 slide 24; 10 p2, p4, p7-8; v2-0426; w1-0404; r57-0415.

**Refuted if.** Rollbacks are rare and resuming from save points costs more than restarting from the base (then save
points serve only the undo of landings, and the per-turn hook is overhead).

### D7. When to stop a unit that runs far past its forecast

**Depends on.** D6 (it stops at a save point), D1 and D3 (the forecast).

**Algorithm.** Check-ins at doubling budgets: the forecast f, then 2f, 4f and so on, in time and in tokens. This is the
doubling search of 03 (p2: start at the prediction and probe outward at doubling distances; the cost grows with the
log of the error, and "even an exceptionally bad predictor cannot do much harm"), and the way 10 learns an unknown
failure rate: "the next estimate is either half or twice the current one" (p7). At each check-in a fact test: the unit
is stuck if the failure output of its target tests is unchanged since the previous check-in and its net diff since
then is empty (no change in behaviour, and the code is back where it was). Otherwise it goes on to the next budget. A
stuck unit stops at its last verified save point and is requeued once, as a fresh session from that point on the next
model of its route table (a fixed table, so the escalation is deterministic); stuck again, it is handed back as
unresolved with its branch and log. A fallback path is needed because optimistic execution does not guarantee progress
(07 slides 57-58: "TSX does not guarantee progress"; "Writing fallback paths still require locks"). The hard stop is
the unit's own token cap (r57-0414: stop at its cap by a checkpoint and a successor).

Speculative copies (backup tasks, a1-0345; LATE, a1-0346) only when the window's price is zero, the unit is on the
critical path, and the measured spread of reruns of the same unit is large; with 3 to 16 workers a 10 % cap allows one
copy from 10 workers up (a1-0407). Off until M8 measures the spread.

**Bound.** Tokens spent on a unit that never finishes are at most twice the budget at which it is stopped (a geometric
sum); the number of check-ins grows with the log of the forecast's error, not the error.

**Inputs.** f: forecast (D1's predictor). Under-forecast: early check-ins, harmless, the unit shows progress and goes on.
Over-forecast: late check-ins, a stuck unit runs to 2f before it is caught. Failure output, net diff, save points, cap:
facts.

**Wrong guess and where caught.** Stopping a unit that would have finished: its work is kept at the save point and a
fresh session resumes it, costing R. Not stopping a stuck one: bounded by the doubling and the cap.

**Alternatives.** Never stop (one stuck session holds the job forever); kill at a fixed multiple of the forecast
(under-forecasts kill healthy units: Tsafrir's dangerous direction, a1-0338); ask the model whether it is stuck (35 % of
done claims contradicted, t7-0100); always run a speculative copy (twice the tokens).

**Ruled out.** Each by the reason given with it.

**Choice.** Doubling check-ins, the two-fact stuck test, one fresh retry on the next route, then hand back; copies off.

**Why.** It needs no trust in the forecast and no word from the model, and its waste is bounded by a factor of 2.

**Rests on.** 03 p2; 10 p7; 07 slides 57-58; 04 p6 ("no algorithm can yield any non-trivial guarantees if preemptions
are not allowed": a unit must be stoppable, here at its save points); a1-0338, a1-0340, a1-0345, a1-0346, a1-0407;
r57-0414; t7-0100.

**Refuted if.** Units stopped as stuck mostly finish when resumed with no change of route (the test is too strict); or
units that pass the test keep looping until the cap (too loose).

### D8. When a landing is accepted

**Depends on.** D6 (revert), D4 (the coverage map).

**Algorithm.** The landing queue validates one unit at a time against the current main line M (serial validation,
09 slide 13). Kept as facts: F(M), the failing tests at M (one full run at the job's base, updated at each landing),
and the coverage map. Unit u is accepted if, on M with u rebased onto it: (1) its target tests pass; (2) every selected
test not in F(M) passes, the selected tests being those whose recorded coverage touches a file u changed, plus u's own
new tests (c1-0403: selection by dependency at the gate, never by prediction); (3) it builds. Tests of F(M) that now
pass leave F. A test that fails in (2) is rerun once on M to tell a flaky test (recorded as such) from a regression.
The full suite runs once per batch of landings, or whenever the check is idle, against F at the batch's start; a new
failure is bisected over the batch's landings and the culprit reverted (D6) and requeued.

**Why.** The jobs start failing, so a green suite is the wrong reference: landing against it "rolled back every fix
while other bugs still failed" (fault K-4). Accepted must mean: did what it claimed, made nothing worse. That is
backward validation against what has already been committed (09 slide 14), with commits one at a time so the history
equals one serial order, and "If each transaction preserves consistency, every serializable schedule preserves
consistency" (08 slide 29), the tests standing for consistency.

**Inputs.** F(M): fact; its error is flaky tests (M7). Coverage map: fact at the base; misses dynamic dependencies, so
selection can miss a regression, which the batch's full suite catches. S: fact.

**Wrong guess and where caught.** A regression that selection misses is found at the batch's full run: one bisect, one
revert, one unit redone.

**Alternatives.** A full green suite (K-4); the full suite on every landing (596 s gives about 6 landings an hour: the
check binds when units are shorter than 10N minutes, w1-0405); selected tests only, never the full suite (regressions
outside the selection never caught); the model's judgement (t7-0100).

**Ruled out.** Each by the record given with it.

**Choice.** Target tests pass, no selected test newly fails against F(M), it builds; full suite per batch with bisect
and revert.

**Why.** It is the only alternative that is both right for a failing start and cheap enough not to make the check the
bottleneck.

**Rests on.** 09 slides 13, 14, 24, 29; 08 slides 29, 34; c1-0403; w1-0405; t7-0100; analysis section 4.

**Refuted if.** The batch's full runs often find regressions the selection missed (widen the selection to import
neighbours); or flaky tests make the queue thrash.

### The place of the model, and how its output is checked

| step | who | checked by |
|---|---|---|
| parts of a free-text request | the model, one call, fixed schema: units, each with a check that can run, dependencies, files expected | the plan validator: named files exist; each check runs and fails at the base (so it can prove the unit); dependencies acyclic; no two units share a check. A plan that fails goes back once, then the job runs as one session (the safe fallback) |
| the work of a unit | the model | D8 |
| resolving a rebase conflict | the model | D8 |
| size forecasts | statistics over the kit's own log, not the model's estimate (the build's plan priced work at under half of what it cost, r57-0170) | D1, D7 against elapsed facts |
| files a unit will change | the file-prediction model (deterministic at run time) | D5 at every save point |
| done | never the model's claim | D8 only |
| split, width, order, run together, detect, pause or redo, save, stop, accept, model route | the algorithms above | their tests and logs |

A list (failing tests, issues, a backlog file) needs no model at all before the work: each item is a unit.

## 3. On a repository the kit has never seen

Every input has a day-one value, so nothing waits on history:

- D1: λ = 1, the forecast-free break-even rule; b from the first helper start and the first landing, measured there.
- D2: memory, processor and the window from readings; S from the first landing; Z unknown until the first finish, so
  the check term starts at the other terms' minimum and is corrected at the first finish.
- D3: no size forecasts: first come, first served by id (still greedy, still within 2); facts such as the number of
  target tests stand in once logged against actual sizes.
- D4: C(u) from one coverage run of the target tests; import graph from the code; co-change and hot files from git
  history; the file-prediction model as trained on other repositories (it is built to transfer).
- D5, D6, D8: facts from git and the tests only.
- D7: no forecast: the first check-in at the median unit size the kit has logged on other repositories.

## 4. Measurements needed

None of these is a question for the owner; each is a count on the kit's own logs or one short run.

| id | what | sets | how |
|---|---|---|---|
| M1 | a helper's start time and fixed tokens on each machine and repository | b in D1, s in D1's marginal test | the first start's meter and clock (59,000 tokens here, hc1-0104) |
| M2 | per-call window growth and base of a solo session | D1's rent in tokens | transcripts, per message id |
| M3 | δ, the measured share of the remainder's time a split saves | x* in D1 | logged split jobs against the solo forecast |
| M4 | size-forecast error per kind and repository, with its sign | λ in D1, D3's worth, D7's first check-in | forecast at start against actual at landing |
| M5 | resume cost of a paused unit: same session resumed against a fresh session from the save point | D5's pause, D6's R, D7's retry | the meter at resume |
| M6 | clash rate of concurrent model units by predicted intersection size: shared file, textual clash, semantic failure at landing | D4's product rule | the D5 and D8 logs |
| M7 | flaky share of the suite | D8 | the rerun-once rule's log |
| M8 | spread of length and tokens across reruns of the same unit | D7's speculative copies | a few reruns of logged units |
| M9 | share of failing tests with the same deepest project frame that one change fixed | D4's merge rule | landed units' changed files against frames |
| M10 | check time with selection against the full suite; how often selection misses | S in D2, D8 | the landing log and the batch runs |
| M11 | the scalability law's a and b per repository | D2's n* term | widths 1, 2, 4 and 8 on one backlog (analysis section 6) |

## 5. Consistency across the decisions

- One measured S feeds D1 (b), D2 (the check term) and D8. One size predictor feeds D1, D3 and D7, and in each of them
  an elapsed fact overrides it.
- D3's factor-2 bound assumes no redo; D4 to D6 make each redo bounded by one save-point interval, so the bound degrades
  by adding that redo to W, not by failing.
- D5's pause frees a worker, so D2's width is not wasted, and D3 fills it.
- D6's commit at every turn end is what makes D5's "the save point before the first change to the file" exact and D7's
  stop cheap.
- D1 and D7 are the same rule: let a fact trigger, let the forecast move the trigger, bound the loss by a factor. 10
  states the same balance for checkpoints: the period is adjusted "so that the aggregate checkpointing cost always
  equals the expected rework cost after failure recovery" (p7).
- D8's failing set F(M) is also D5's read check and D4's backstop.
- Every forecast has a fact that replaces it during the run: size by the clock and meter; write set by the branch diff;
  Z by the check's queue; overlap by `git merge-tree`; done by the tests.

Limits that hold for the whole design:
- A free-text job that does not break into parts with checks that can run is run as one session: no speed-up there,
  and none is possible in any design (analysis section 1).
- Model sessions are preemptible only at a cost (the resume). Bounds that need free preemption (04's non-clairvoyant
  scheduling, p6-8) are not claimed.
- Semantic clashes outside what the tests cover have no detector (06 p32: "there is no solution to extinguish merge
  conflicts").
- D1's bound is on a simplified cost model (the remainder saves the measured share δ); D3's on a known DAG.
- 06 and 05 measured human developers' tasks (Rails projects with Cucumber tests; 744 GitHub repositories); their rates
  are not rates for model units, which is why D4 uses them for the shape of the rule and M6 for its numbers.

## 6. Sources and the passages used

| no. | source | passages used |
|---|---|---|
| 01 | CMU 15-418/618, lecture 8, work distribution and scheduling (Fall 2026) | slides 3, 9, 12-13, 15-16, 19-20, 28-29, 45 |
| 02 | CMU 15-210, parallel scheduling | slides 6, 17-18, 23-25, 28 |
| 03 | Mitzenmacher and Vassilvitskii, "Algorithms with Predictions" (arXiv 2006.09123) | p2 (binary search, ski rental), p3 (consistency, robustness), p5 (learned Bloom filter), p6 (what to predict), p8-11 (scheduling, price of misprediction) |
| 04 | Kumar, Purohit and Svitkina, "Improving Online Algorithms via ML Predictions" (arXiv 2407.17712) | p2-5 (Algorithms 1-3, Theorems 2.2-2.3), p6-8 (non-clairvoyant scheduling, Lemma 3.1) |
| 05 | Owhadi-Kareshk, Nadi and Rubin, "Predicting Merge Conflicts in Collaborative Software Development" (arXiv 1907.06274) | p1, p5-6, p8-10 |
| 06 | Rocha and Borba, "Using acceptance tests to predict merge conflict risk", EMSE 28:27 (2023) | p2-3, p9-10, p18-20, p24-26, p28, p32 |
| 07 | CMU 15-418/618, transactional memory (Fall 2026) | slides 34, 38-46, 57-58 |
| 08 | CMU 15-445/645, lecture 17, concurrency control theory (Fall 2025) | slides 7, 15, 18, 29-30, 34, 36, 43 |
| 09 | CMU 15-445/645, lecture 19, timestamp ordering and optimistic control (Fall 2025) | slides 5, 9-10, 13-14, 17-18, 24-25, 28-29, 48 |
| 10 | Benoit and others, "Checkpointing à la Young/Daly: An Overview", IC3 2022 (hal-03830322) | p2 (formula), p4 (free checkpoints), p5 (fork-join tail), p6 (expected makespan is #P-complete), p7 (unknown rate, balance, silent errors), p8 (verify before saving) |

Reading notes with the exact quotes: `docs/program/hypotheses/KIT-DECISION-LAYER-2026-12-01.notes.md` (sources 01 to
10) and the records added under the prefix `kd1` (all ten).

## 7. What was actually done

- All ten texts were read in full by this session, page by page, from the `pdftotext -layout` files; no helper, no web
  fetch, no summary. Formulas whose symbols the text lost (02, 03, 04, 10) were read from the words around them; no page
  was rendered as an image.
- Records looked up: r57-0414, r57-0415, c1-0300, c1-0403, w1-0400 to w1-0407, a1-0337 to a1-0340, a1-0345, a1-0346,
  a1-0406, a1-0407, r57-0312, x05-0303, x05-0336, v2-0426, r58-0300, r58-0042, t7-0100, hc1-0104.
- The bounds marked "derived here" (D1's discounted rent-or-buy) are this session's arithmetic on the sources'
  arguments, not quoted results.
- Not done: no graph-of-thoughts records, no refuter, no build, no run.
- Finished by a successor session after the window ceiling (hand-over:
  research-tree/build/units/kit-decision-layer/HANDOVER.md); the successor checked quotes and record ids and changed
  only: the 97 % of re-read tokens cited to t1-0108 (it had t1-0500, the open task to measure it) in D1's currency
  bullet and its "Rests on"; D4's sentence on w1-0331 said to state what that record holds (ordering by write sets
  needs them in advance); the quote marks around "slop" set as in 01 slide 16; source 10's title capitalised as printed;
  section 6's note on where the reading notes and records are. Every other quote was found at the page or slide cited
  (two-column layout and lost symbols checked by hand in 05 and 10). The units copy stays as the record of what the
  research session wrote.
