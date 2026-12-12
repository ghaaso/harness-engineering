# The kit's decision layer as one algorithm: model, class, proofs, constants (1 December 2026)

Status: **hypothesis**. Quoted parts are cited by source and page and were opened at the page; parts marked
**[derived here]** are this session's own arguments; nothing has run on the kit. Written by the second designer session
(Opus, kind analyse), from the ten approved readings (all read in full by the two designer sessions; notes with quotes:
`KIT-ALGORITHM-2026-12-01.notes.md`) and the two reviews (`research-tree/build/units/kit-decision-layer/REVIEW-FABLE.md`,
`REVIEW-CODEX.md`). The owner's words and the task: `research-tree/build/units/kit-algorithm/HANDOVER.md` section 1.

Not reached by a graph of thoughts: one designer reasoning from the readings and the reviews; no scored thoughts, no
ledger (rule 10 was not asked for here).

## 0. The answer first

- **The model.** A job is an online, non-clairvoyant two-stage flexible flow shop, FF2(Pm, 1) | r_j, prec | Cmax
  (Pinedo p10): m model sessions in their own copies (stage 1, durations unknown until a unit ends), then one serial
  landing check (stage 2). Work (tokens) is a second cost. Three established problems sit inside it: when to make a
  unit (granularity control, heartbeat scheduling, source 07), how to land without cascades (recoverable,
  cascadeless and strict executions, source 08, run as a dependent pipeline that tests ahead, source 09), and when to
  restart a unit whose run length is random (Las Vegas restarts, source 10).
- **The algorithm.** One state, six events in a total order, one handler per event, one dispatch step after each batch
  of events. No forecast decides anything; no worker is held idle; nothing unpublished is ever read by a session.
- **The guarantees** (k = 1 on day one; m workers; S one check run; R the rework that only concurrency causes):
  1. Work, in time and in tokens: at most (1 + 1/k) times one session's work, plus R (heartbeat Theorem 2, p6).
  2. Time: at most (1 + 1/k) times one session's time, plus one check run, plus R **[derived here]**.
  3. Time against the best possible schedule of the same runs: C ≤ W/m + (1 - 1/m)·P + r + B ≤ 3·OPT
     **[derived here]** (Graham's chain argument, source 05 p1567-1568, Sgall p8, with the check as a second resource).
     No deterministic rule that does not know unit lengths beats 2 - 1/m even without a check (Sgall Theorem 5, p20),
     so the gap to the best possible guarantee is at most a factor 1.5.
  4. The four invariants (obligations, recoverable landings, visible completeness, a unit list that follows the facts)
     hold after every event (section 3, lemma 1).
- **What it cannot guarantee.** R (clashes in meaning, rebases, duplicate work in flight): measured and capped by a
  stop rule, never bounded in advance. A plan that leaves part of the request out: made visible, not proven complete.
  A clash that no test sees. Independence of restarts (Luby's assumption).
- **Whom it serves.** Of his 972 jobs, 34 % (78 % of active time) write two or more files and pass the first heartbeat
  with a 1-second check; 26 % (75 % of time) with a 596-second check. Every other job runs as exactly one session, with
  nothing added (measured from his transcripts; step 1 and section 4).

## 1. The formal model

### 1.1 Objects

- **Main line** M: a sequence of published revisions M_0 (the job's base), M_1, ... Only the dispatcher's publish step
  writes it, one revision at a time, by compare-and-set on the expected parent.
- **Tests**: stable ids. A full run of the project's test command on a tree X gives pass(X), fail(X), and the set of
  ids that ran. **Obligations** K_i: the ids that must pass on M_i. K_0 = pass(M_0).
- **Items**: the job's latent work. For a list job (failing tests, a list of issues) the items are the list (a fact).
  For a free-text job there are none until the first heartbeat, when the session holding the job writes the rest of its
  work as parts, each with acceptance tests it writes now and that fail on M (section 2.3).
- **Unit** u: a contiguous range of items held by one session, with a base b(u) (a published revision), targets T(u)
  (test ids, pinned by the content hash of their files at the moment they were named), declared predecessors, a status
  (ready, running, queued, checking, published, closed, stopped), and two credits (time, tokens since its last
  promotion). The first unit is the holder H: the whole job, run as one normal session.
- **Outcomes** O: the requested results. Each outcome cites the sentences of the request it covers and is either
  attached to acceptance tests or marked unverified with a reason.
- **Progress record** per running unit, taken at each save point (each item commit): tree hash, which targets pass,
  failure signature (test id, error type, top project frames).

### 1.2 The machine

- Stage 1: m identical workers (the width from the decision rule r57-0414, smallest over memory, processor, token
  windows and the check). A unit occupies one worker for an unknown time p_u, which includes its start, its reading
  and its own work. A worker is freed when its unit ends (it does not wait for its landing: Fable F6's form).
- Stage 2: the check. One run on tree X takes S (measured at the base run). With testing ahead, up to c runs at once on
  the speculative trees of the queue (source 09). Every check run is a full run of the test command on the exact tree
  that would be published.
- Precedence: v needs u ⇒ v becomes ready only when u is **published** (cascadeless, 1.4 I2). Units released during the
  run (a landing reveals a new failure; the owner adds an item) are successors of the event that revealed them.
- Rework: a candidate that fails its check returns its unit to stage 1 as a new run on the current M.

### 1.3 The two costs and the objective

Time: the makespan C (the job's end). Work: W, the sum of stage-1 run lengths, counted on two clocks, time and tokens.
"Consistent" (the owner, HANDOVER.md section 1): a guarantee on every job, never much worse than one session in either
cost and near the best possible in time, not speed-up on every job. The solo reference: the same job done by one
session, work w (time w_t, tokens w_k), time T_solo ≥ w_t.

### 1.4 What is unknown

Sgall's "unknown running times" paradigm (p3): "the running time of a job is unknown until the job finishes; an
on-line algorithm only knows whether a job is still running or not". Also unknown in advance: which files a unit will
change, whether two units clash, the cause behind each failure, the size of the job. The scheduler is in the position
BHG give theirs (p21): it "can predict neither the operations that will be submitted in the future nor the relative
order in which these operations will be submitted".

### 1.5 The invariants

- **I1, obligations (Codex 1).** For every published M_i: every id in K_i ran and passed on M_i. K_{i+1} = pass(M_{i+1})
  minus ids shown flaky; K never loses an id except a flaky one, which moves to the report's unverified list. A
  candidate behind other queued candidates also owes their targets (they promised to pass them).
- **I2, recoverable and cascadeless landings (Fable F10).** Every session reads only published revisions: its base is
  some M_i and it rebases only onto some M_j. BHG p9: a system "is cascadeless if it ensures that every transaction
  reads only those values that were written by committed transactions"; p11: strict executions "avoid cascading aborts
  and are recoverable". Speculative trees exist only inside the check queue, where a reset costs check time and no
  model work. Nothing is reported to the owner as done before it is published (BHG p8: output deferred "until after T
  commits").
- **I3, completeness made visible (Codex 3, Fable F2 in part).** At the job's close every outcome is either verified
  (its tests pass on the final M) or listed unverified with its reason, and every sentence of the request is cited by
  an outcome or listed as not covered. No fact can prove a plan complete; the invariant makes every gap appear in the
  report instead of in a later surprise.
- **I4, the unit list follows the facts (Fable F2).** After each publication every unit whose targets all pass on the
  new M is closed (running ones are stopped), and no candidate is published whose targets already passed without it.

### 1.6 The established class

- The placement problem is P | r_j, prec | Cmax with unknown running times, extended by a single serial second stage:
  in Pinedo's notation a flexible flow shop FF2 with m machines at stage 1 and one at stage 2, with unlimited storage
  between them (p10, p165). Sgall p7-8: list scheduling is 2 - 1/m competitive for the first stage alone, with release
  times and precedence; Theorem 5 (p20): no deterministic algorithm beats it with unknown running times. The material
  gives no bound for FF2(Pm, 1) with unknown stage-1 times: section 3 derives one.
- The split is granularity control: heartbeat scheduling (07), whose bounds hold "for all programs" and "cannot be
  defeated by adversarial programs" (p3).
- The landing is concurrency control with recovery: serialisable (BHG p13), recoverable, cascadeless and strict (p7, p9,
  p11), done by a dependent pipeline (09).
- A stuck unit is a Las Vegas run: correct when it stops (its check passes), length random. Luby, Sinclair and
  Zuckerman: a universal restart series within O(ℓ log ℓ) of the best cutoff that knows the distribution (Theorem 5,
  p9), and no universal series does better than (1/8)·ℓ log ℓ (Theorem 7, p11).

## 2. The algorithm

### 2.1 State

M, K, fail(M); the units with their status, ranges, bases, pinned targets, credits, progress records and Luby index;
the ready list (oldest first); the check queue (first come, first served) with each item's speculative tree; the
check window c_w; the outcomes; the rework account R (time, tokens); the job-stop flag; the measured constants.

### 2.2 Events and their total order

Each event is stamped when the dispatcher receives it. Events with the same stamp are handled in this order, and within
one kind by unit age:

1. **CheckFinished** (a check run ended): it changes M, K and the failing set, which every other decision reads.
2. **UnitFinished** (a session ended its range): it frees a worker and fills the queue.
3. **UnitStopped** (a stop by the progress test, by the window ceiling of r57-0414, or by I4's closing).
4. **ResourceCrossing** (a token window or memory crossed a line): it changes the width and the fit test.
5. **OwnerInput** (an item added, a stop).
6. **SavePoint** (a session committed an item; a tool-call tick, which only adds to the credits).

After each batch of same-stamp events, **Dispatch** runs once. Every handler is a fixed function of the state and the
event, so the algorithm can be replayed on recorded events and checked on small cases exhaustively (Fable F3, F17).

### 2.3 Handlers

```
JobStart(request, repo):
  if the repo has no test command that runs: run one session; report every outcome unverified; done   # "no check" state
  M ← M_0 ← head; start BaseRun(M_0) in the background      # full test command: K_0, fail(M_0), S, check memory, c_max
  start holder H on the whole job, base M_0, credits 0, range = the list items (none for free text)

SavePoint(u, Δtime, Δtokens, tree, targets passing, signature):
  credits(u) += (Δtime, Δtokens)
  if item commit: record progress; if it is a new best (more targets pass): reset u's stall counter
  if (tree, targets passing, signature) was seen before for u, or u's tokens since its last new best > t0 · L(i_u):
      UnitStopped(u, stuck, signature)                     # L = 1,1,2,1,1,2,4,... (Luby p9), i_u = u's restart index

UnitFinished(u, branch): free u's worker; append u to the check queue

CheckFinished(x, results on its tree X):
  ids that failed: run them once more on X; an id with two outcomes on one tree is flaky: out of K, into the report
  x passes iff every id in K ∪ targets of the items ahead of x ∪ T(x) ran and passed on X,
               no pinned target file of x changed, and T(x) did not already pass on the tree ahead of x
  if T(x) already passed on the tree ahead: close x's unit (a landing ahead did its work); drop x
  else if x passes and x is the head: publish X (compare-and-set on parent M); M ← X; K ← pass(X) minus flaky;
        close every unit whose targets all pass on M (stop the running ones);
        release a unit for each failing target whose signature is new (list jobs);  c_w ← min(c_max, c_w + 1)
  else if x fails: drop x; its unit becomes ready again (fresh session, base M; R += the redo when it ends);
        items behind x restart their runs without x;  c_w ← max(1, c_w / 2)
  (a passing x behind the head waits for the head's result; Zuul's dependent pipeline, 09)

UnitStopped(u, reason, signature):
  free u's worker; if reason = closed: done
  if signature equals the stop signature of another unit or of an earlier run of u: set job-stop; report the signature
  else if not job-stop: u becomes ready again from its last best save point, i_u += 1   # a fresh, independent run

ResourceCrossing: recompute m and the fit test (r57-0414); nothing running is stopped except at the memory floor
OwnerInput: add items to H's range (or a new unit after H ends); a stop sets job-stop

Dispatch:
  1. Check: while running check runs < c_w and a queued item has no run: merge it onto M plus the items ahead
     (git, the actual trees); a text conflict counts as a failed check (its unit rebases: rework); else start its run.
  2. Placement: while a worker is free and the ready list is not empty: start the oldest ready unit in a fresh
     session, in its own copy, at base M.                                   # list scheduling, oldest first
  3. Promotion, for each running holder h, oldest first, while a worker is free and the ready list is empty:
     if credit_time(h) ≥ k·τ_time and credit_tok(h) ≥ k·τ_tok, h's range has at least two unstarted items whose
        predecessors are published, the start fits every window (r57-0414), job-stop is off, and R ≤ (work done)/k:
        if h is a free-text holder with no items yet: ask h for its plan (outcomes citing the request, parts with
          acceptance tests that fail on M, predecessors); publish the tests through the check; its items become h's range
        move the later half of h's unstarted items to a new ready unit; credits(h) ← 0; go to step 2
```

A session works its range in order, commits after each item and re-reads its range file before each item (the
heartbeat's polling "in between every sequential block", 07 p7); a promotion moves only unstarted items (the B-link
split of unstarted keys, t1-0401). The later half is the oldest frame: in 07 a loop's promotion "splits the range of
that loop in half" (p8) and "the oldest PAIRL frame" is the one promoted (p5-6).

### 2.4 Where the model still decides (Fable W8)

The work of each unit; the plan of a free-text job at its first heartbeat (what the parts are, their acceptance tests,
the outcome list); each rebase after a text conflict. Never: when to split, where a unit runs, which lands, what is
accepted, when a unit stops.

## 3. Proofs

**Lemma 1 (the invariants hold after every event).** [derived here] I1: M changes only in CheckFinished, only to a tree
on which every id of K and of the targets ahead ran and passed; flaky ids leave K only with their two outcomes on one
tree recorded. I2: a session starts or restarts only at base M (Dispatch step 2, UnitStopped), and M is only ever a
published tree; speculative trees are never given to a session. Publication is the only write to the main line and is
a compare-and-set, so it is strict in BHG's sense (p11). I4: CheckFinished closes every unit whose targets pass on the
new M, and rejects x when T(x) passed on the tree ahead (which, for the head, is M). I3: the report is built at close
from O; an outcome without passing tests is unverified by construction. ∎

**Lemma 2 (greedy at both stages).** [derived here] After every Dispatch: no worker is free while the ready list is
non-empty (step 2), and the check is not idle while an unchecked item waits (step 1, c_w ≥ 1). Nothing holds a ready
unit back: there is no forecast, reservation or pause (the first design's D4 and D5 are gone).

**Theorem A (work, heartbeat).** 07 Theorem 2 (p6): work(heartbeat) ≤ (1 + τ/N)·work(sequential). Here a promotion needs
credit ≥ k·τ on both clocks, so with n promotions n·k·τ ≤ w on each clock, and each promotion adds at most τ. Hence
W_t ≤ (1 + 1/k)·w_t + R_t and W_k ≤ (1 + 1/k)·w_k + R_k. Assumption H1 (not in the source): an item costs a helper no
more, beyond τ, than it would cost the holder; τ is therefore measured to include the helper's start and its whole
reading before its first write (section 4). In tokens H1 is likely favourable (a helper's window is smaller than a long
holder's), but it is not measured.

**Theorem B (never much worse than one session in time).** [derived here] At every instant before the end some worker
or the check is busy, or the remaining units are unreleased (if no unit runs and nothing waits at the check, every
unfinished unit lacks a published predecessor, which would have to be running or queued). So C ≤ W_t + ΣS + r. Each
landing's check run is charged to its promotion (τ_time includes one S) and failed runs to R, so
C ≤ (1 + 1/k)·w_t + S + r + R_t ≤ (1 + 1/k)·T_solo + S + R_t for a job with no releases. At k = 1: twice one session,
plus one check run, plus R. A job that never reaches the first heartbeat, or never has two unstarted items, is never
split: its cost is exactly one session's (Theorem A with n = 0).

**Theorem C (near the best schedule of the same runs).** [derived here; the chain step is Graham's (05 p1567-1568:
"P_i should not have been idle ... since at least one task, namely T_jk, was eligible") and Sgall's (p8)]
Take the realised runs (every stage-1 run including reworks and restarts, every check run) and let OPT be the best
schedule of them with the same precedence and releases. Build a chain backwards: J_1 is the unit whose check ends last
(at C); J_{i+1} is the predecessor of J_i published last, if that publication is later than J_i's release; else stop
at J_k. The intervals [0, a_k) and [a_i, e_i] (a_i: J_i becomes ready; e_i: its check ends; e_{i+1} = a_i) cover
[0, C]. Inside [a_i, e_i] the unit J_i is in one of four phases: waiting for a worker (all m workers busy, by lemma 2),
running (at most m - 1 idle), waiting for or in the check (the check busy, by lemma 2), and before a_k nothing is ready
of the chain. Counting idle worker time, m·C ≤ W + (m - 1)·P + m·B + m·r, so

  C ≤ W/m + (1 - 1/m)·P + r + B,

with P the chain's stage-1 time, r = a_k, and B the check's busy time during the chain's check phases. Each term is at
most OPT: W/m (m workers), r + P plus the chain's own checks (the chain runs in sequence), and B ≤ ΣS (one check).
Hence C ≤ 3·OPT. With c > 1 check runs at once, B is still at most the serial busy time: each queue item's result
comes no later than under one-at-a-time testing (if the item ahead fails, the item behind restarts when that failure is
known, exactly when it would have started serially; if it passes, it ends earlier), provided the c runs do not slow
each other (c_max is set from the base run's memory and processor use for that reason). Zuul states the same two ends:
"In the best case, as many changes as execution contexts are available may be tested in parallel and merged at once.
In the worst case, changes are tested one at a time" (09, Testing in parallel).

**Lower bound (quoted).** Sgall Theorem 5 (p20): "For batch-style scheduling with unknown running times, no deterministic
algorithm is better than (2 - 1/m)-competitive". Set S → 0 and the kit is that problem, so no rule can promise better
than 2 - 1/m; theorem C promises 3. Whether 3 can be lowered for FF2(Pm, 1) is not known from the reading.

**Theorem D (span, heartbeat).** 07 Theorem 3 (p6-7): span(heartbeat) ≤ (1 + N/τ)·span(parallel), which "critically relies
on the fact that we systematically promote the oldest promotable frame" (p7). With N = k·τ the chain's stage-1 part is
at most (1 + k)·s, s the span of the fully split job. For a list job with independent items P ≤ (1 + k)·s; with declared
predecessors each chain step adds its predecessor's check. Combined with theorem C:

  C ≤ (1 + 1/k)·w_t/m + (1 + k)·s + r + B   (+ R_t through W).

The promotion here also waits for a free worker; delays happen only while every worker is busy, time already counted in
W/m. [derived here; a sketch, not a proof of the heartbeat semantics with that condition]

**The choice k = 1.** [derived here] Against T* = max(w_t/m, s), a lower bound on any schedule, theorems B and D give a
ratio of at most min{(1 + 1/k)·m·a, (1 + 1/k)·a + (1 + k)·b} with a = w_t/(m·T*), b = s/T*, max(a, b) = 1. The worst job
has a = b = 1, where the ratio is min{(1 + 1/k)·m, 2 + k + 1/k}; for m ≥ 3 it is smallest at k = 1, value 4. This is the
break-even rule of ski rental (03: "Ratio (d+T)/min(d+1,T) minimized at d+1=T"): work until the work done equals the
cost of one promotion, then promote. When a job's measured slackness x = w_t/(m·s) exceeds 1, the bound is smallest
at k = √x (ratio (1 + 1/√x)²), so measurements can only raise k from 1, never lower it.

**Restarts.** Luby Theorem 5 (p9): T(S_univ, p) ≤ 192·ℓ_p·(log ℓ_p + 5) for every distribution, with ℓ_p the expected
time of the best fixed cutoff for p; Theorem 7 (p11): every universal strategy has some p with T ≥ (1/8)·ℓ log ℓ. Remark
(c) (p11): "any other constant factor would do just as well, provided the number of runs is adjusted to preserve the
property that the total running time for runs of each length is balanced", and the time unit is free. What the source
assumes and the kit does not give: each run is an independent restart from the beginning (a fresh session from the
unit's last best save point is neither independent of the last one, same model and same brief, nor a restart from the
beginning), and the only fact is "stopped or not" (the kit has progress facts and resets the counter on a new best).
So the restart rule is a hypothesis on a quoted mechanism, and the job-stop on a repeated signature is the guard for
the case where restarts are plainly not independent (a fault common to all units: Fable F7). The price is also the
source's: a healthy unit with no new best for a long stretch is cut and rerun, a log factor in the worst case.

**What each proof assumes and where sessions differ.**

| result | source assumes | the kit | effect |
|---|---|---|---|
| A, work | a promotion costs τ, the promoted branch no more than sequentially | τ includes start and reading (measured); concurrency rework | holds plus R; H1 unmeasured |
| B, against one session | [derived] | releases by the owner; R | holds plus S, R |
| C, best schedule | Graham, Sgall: greedy, one resource | a second resource (the check); reworks are new runs | derived bound 3, against the same realised runs; rework a concurrent schedule causes is not in OPT |
| D, span | oldest frame promoted; promotion when credit ≥ N | promotion also needs a free worker and the fit test | sketch only |
| restarts | independent runs, black box | same model and brief; progress facts | hypothesis; job-stop guards correlation |
| I2 | BHG: transactions read and write data items | sessions read trees; "commit" = publication | the definitions carry over to trees; clashes in meaning are outside |

## 4. Day-one constants

Measured on 1 December 2026 from his transcripts on this PC (scripts in the scratchpad, run on
`research-tree/build/units/kit-algorithm/jobs.jsonl` and the 1,474 helper transcripts under the project folders; no
run of the kit). Each is replaced by the kit's own first measurement in the repository at hand.

| constant | day-one value | basis | replaced by |
|---|---|---|---|
| S, one check run | this job's base run | the base run is needed anyway for K_0 (Fable F12) | each check run's time (mean) |
| τ_time | 4.2 s + 210 s + S | helper start, median of 908 (`constants.json`); helper time to its first write, median of 1,085 | the kit's own helpers |
| τ_tok | 1.26 M tokens | tokens a helper spends before its first write, median of 1,085 (p25 0.44 M, p75 2.95 M; 15 calls); hc1-0104's 59 K is only its first call | the kit's own helpers |
| k | 1 | the minimax choice of section 3 | √x once the kit's logs give a job class's x = w/(m·s) > 1 |
| N_time, N_tok | k·τ | heartbeat (07 p3) | follows τ and k |
| m | r57-0414's width | memory, processor, windows; the check term c·Z/S' + 1 once Z and S' are measured in the job | the same rule |
| Z (unit length) | 341 s | a writing helper's life, median of 1,085 (p90 1,520 s) | the job's own units |
| c_max | from the base run | free memory / the test command's peak memory, capped by threads / threads it used | each run |
| c_w | starts at c_max; +1 per publication, halved per failure, at least 1 | Zuul's window rule (09, Pipeline Window) | adapts per job |
| t0, Luby's time unit | 10.9 M tokens | a writing helper's total tokens, p90 of 1,085 (median 2.76 M): nine in ten healthy runs are never cut in their first run | the kit's units |
| job-stop | 2 equal stop signatures | the fewest that can show a common cause | none: a fact |
| rework stop | R > (work done)/k | Karger's break-even (03): stop buying parallel work when the rework paid equals the overhead allowed | none |

Checks on these values: the two clocks agree (τ_tok/τ_time ≈ 5,900 tokens a second; a helper's own rate, median of
1,331, is 6,860), so requiring both credits barely delays a promotion. With S of 120 to 596 s (this repository's full
suite) and Z = 341 s, the check saturates at about 1.6 to 3.8 workers per check run (c·Z/S + 1): on such a suite the
check, not the model, is the limit, and testing ahead (c > 1) is where the speed comes from. On his large jobs the
achieved parallelism when the model ran helpers by hand was 2.2 (median of 174; work over wall time), a lower bound on
their slackness w/s; it does not move k above 1.

What one promotion costs at these values: about 1.26 M tokens and 3.6 minutes plus S. A median large job (14.2 M
tokens, 40 minutes of work, 369 jobs) passes the first heartbeat; split into four it pays about 3.8 M tokens (27 %),
inside the bound of 100 %.

## 5. The two reviews, finding by finding

| finding | verdict | how |
|---|---|---|
| F1 speed-up narrow | partly | Counted (step 1): 34 % of jobs, 78 % of time can split at all; 10 % / 40 % have tests a check can use. The algorithm adds nothing to the rest (theorem B, n = 0). Holder-written acceptance tests widen the class to projects with a test runner; the share that gains is not measured. |
| F2 units decided by nobody | partly | List jobs: the units are the list (a fact), split only by the heartbeat. Free text: the holder's plan (a model) decides, made auditable by I3. The list follows the facts after every publication (I4); a running unit whose target passes is stopped; a landing is accepted only if its target failed without it. Groups by frame are gone (no hard merge). |
| F3 rules, not an algorithm | answered | Section 2: one state, six events, total order, one handler each. Its 22 open points: 1, 2, 18, 19, 20 removed with D1 to D4 (no ski-rental split, no overlap ranking, one order: oldest first); 3, 4, 5, 6 removed with D5 (no pause); 7 a rebase is a failed check plus rework; 8 save point = item commit; 9 to 12 the stop rule (Luby budget in tokens since the last new best; job-stop; no model change); 13 c_w and "idle" = no run while an item waits; 14 no tests = "no check" state; 15 two runs on one tree; 16 no coverage map; 17 no frames used; 21 a failed tool call of the dispatcher is a failed check or a failed start, retried once, then job-stop (not measured); 22 section 2.2. |
| F4 clash bound false | answered | No pause and no roll-back. A text clash is found at the merge onto the actual trees and costs the later unit's rebase (rework, in R), never a discarded branch. |
| F5 factor 2 not shown | answered | Theorem C: 3·OPT with the check as a second resource, derived; greedy kept because nothing holds a unit back; no edges added during the run except declared ones and releases. |
| F6 check term overloads | answered | The Z form c·Z/S' + 1 (worker freed at the end of its unit); not needed for the bounds (B is additive). |
| F7 stop rule empty | partly | Progress facts at save points; stuck = a state seen before, or no new best over the Luby budget; job-stop on a repeated signature. Independence of restarts is assumed, not met. |
| F8 extra-worker test | answered | Removed: greedy placement plus the heartbeat. |
| F9 ratio on the wrong model | answered | Replaced by heartbeat's work and span bounds with τ measured to include re-reading; a token version (theorem A). |
| F10 revert cascades | answered | I2: sessions read only published trees; speculation stays in the check queue; publication only after the exact tree passed every obligation. No revert of a published landing is needed by the algorithm. |
| F11 inputs not facts | partly | Targets pinned by hash and written by the holder, not by the unit; every expected id must have run; full runs only (no selection, no coverage map); flaky by two runs on one tree. Still a model: the acceptance tests of free text. |
| F12 day one | answered | Section 4: each constant has a measured value; the base run starts with the holder. Width starts narrow by construction: one promotion per N of a holder's work. |
| F13 save points | partly | A save point is an item commit; credit ticks come from tool calls; restarts are fresh sessions, so no session's memory goes out of step with its files. Whether the harness's events reach the dispatcher as assumed is not checked against the kit's code. |
| F14 pause rests on an analogy | answered | No pause. |
| F15 overlap ranking | answered | Dropped. |
| F16 tokens unbounded | answered | Theorem A in tokens: (1 + 1/k)·w_k + R_k; the free-text plan is made only after the first heartbeat, so small jobs pay nothing; the r57-0414 fit test applies at every promotion. R is measured, not bounded. |
| F17 "deterministic" | answered | The handlers are a fixed function of events; runs differ because events do. Guarantees are worst-case ratios, never exactness; only the checks (git's merge, the tests) are exact. |
| F18 loops outdated | answered | Event-driven; the only clock is the credit, read at events. |
| F19 better-known methods | partly | Heartbeat, a dependent pipeline and the restart series are used, each read in full. Failure bucketing and fault localisation (ReBucket, Tarantula, Ochiai), speculative merging (Crystal) and build-graph test selection were not on the reading list and are not used. |
| W1 "a fact triggers" | answered | True now: no forecast decides; shipped constants are measurements replaced by the job's own. |
| W2 landing order | answered | First come, first served at the check; publication one at a time; runs ahead in parallel. |
| W3 flaky test | answered | A second run on the same tree. |
| W4 order of r57-0416 | answered | Oldest first, which is r57-0416's first come, first served for one-worker units. |
| W5 10 p7 misused | answered | The stop rule rests on Luby (source 10 of this round), not on the old 10 p7. |
| W6 git calls | answered | One merge per check run; none per save point. |
| W7 checkpointing free | n/a | D6 is gone. |
| W8 where the model is | answered | Section 2.4. |
| Codex 1 lost obligation | answered | I1: the candidate owes K and the targets ahead; Codex's table fails at unit 2 (A is in K after unit 1's publication, or a target ahead). Every expected id must have run. Each item has its own exact-tree result, so no bisect; two changes that each break a test each fail on their own tree. Provisional and published states are separate (the queue and M). Inconclusive results: a failure on two runs is a failure (its unit is redone); a mixed result makes the id flaky. |
| Codex 2 roll-back and semantic clash | partly | No roll-back (answered). The duplicate fix is judged on the tree ahead without B (answered, at no extra run). Structural conflicts are found by merging the actual trees (answered). A clash in meaning that no test sees (milliseconds against seconds) is not caught: cannot be answered by this algorithm; it needs cross-unit contract tests, not designed here. |
| Codex 3 plan omits the request | partly | I3 and the request-sentence coverage list make an omission visible; a sentence cited but misread is not caught; no fact proves a plan complete. |
| Codex 4 two dispatchers differ | answered | One handler per event, a total order of events, and no rule needs another rule's output in a cycle (the width comes from r57-0414 alone, the split from the credits, the order from age). Its four rows: start a helper iff credits ≥ N and a worker is free; oldest first; no hold; the event order of 2.2. Codex's own list of what to persist is cut off in the paste. |

## 6. What is not known, and what would refute it

- Not measured: R on model units (the price of concurrency the bound cannot hold); H1 (an item costs a helper no more
  than the holder, beyond τ); whether restarts of one unit are close to independent; the share of jobs whose free-text
  plans the holder can give testable parts; the flaky share; how much testing ahead the machine carries (c_max).
- Refuted if: on recorded events, a replay of the handlers holds a worker idle while a unit is ready, or publishes a
  tree on which an obligation did not run and pass (a fault in the algorithm, since lemmas 1 and 2 say it cannot); on
  real jobs, measured work exceeds (1 + 1/k)·w + R with R counted as defined (H1 false), or time exceeds the bound of
  theorem C on the realised runs (the derivation is wrong).
- Not tested here: a second repository, other languages and test runners, projects without a test command (they get
  one session), the Mac projects of the kit's evaluation.

## 7. Sources (all read in full by the two designer sessions; pages opened for each passage cited above)

01 Wayne, Kleinberg-Tardos slides 4 (p28, p31-33); 02 slides 11 (p6-11); 03 Karger, MIT 6.854 notes 25 (ski rental,
lower bounds); 04 Sgall 1998 (p3, p7-8, p20); 05 Graham 1966 (p1567-1571); 06 Schwiegelshohn after Pinedo (p10,
p165-168); 07 Acar and others 2018 (p2-3, p5-8); 08 Bernstein, Hadzilacos and Goodman, chapter 1 (p7-11, p13-16, p20-21);
09 Zuul project gating (Testing in parallel, Pipeline Window, Global Repo State); 10 Luby, Sinclair and Zuckerman 1993
(p1-11). Copies: `C:\Users\User\Documents\projects\research-runs\kit-algorithm-2026-12-01\sources\`.
