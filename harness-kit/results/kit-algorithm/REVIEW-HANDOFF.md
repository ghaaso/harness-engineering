# Hand-off: adversarial review of the Harness Kit's decision layer as one algorithm (1 December 2026)

For any reviewer, human or model. Self-contained: a reader without the repository can work from this file alone (the
document's sections 1 to 4 are copied word for word in the appendix); a reader with it should also open the files in
section 8. Job: find what is wrong with the algorithm, not confirm it. A Fable session reviews the same document at the
same time, independently; do not read its report before writing yours.

## 1. What the work is

**The kit.** The Harness Kit is a plugin that runs one coding job (fix these failing tests, do these issues, build this
feature) across several model sessions at once. Each session works one **unit** of the job in its own git worktree on
its own branch; finished units **land** one at a time on the main line through one serial **check** (build and tests).

**The measured problems that started this work** (from the analysis `KIT-THROUGHPUT-2026-11-30.md` and round 1's
hand-off): the model deciding at run time never split a job (0 of 114 runs); a backlog run averaged 1.8 helpers at once
over 547 minutes; on a small job splitting cost about 4 times one session; a helper costs about 59,000 tokens before
doing anything (record hc1-0104; the document under review says this is only a helper's first call and measures 1.26 M
tokens before a helper's first write); one full test suite of this repository takes 596 s; one `git stash` served every
worktree, so units mixed each other's changes (fault K-3); landing required a green suite, so it rolled back every fix
while other bugs still failed (fault K-4).

**Round 1.** A first decision-layer design (eight decisions D1 to D8: split, width, order, run together, detect clashes,
save points, stop, accept) was reviewed adversarially by Fable and by Codex. Both found it a set of rules rather than one
algorithm; several bounds were wrong or applied to a different machine (section 5 lists every finding).

**Step 1, a count before the redesign** (`STEP1-COUNT.md`; measured from the owner's own Claude Code transcripts on this
PC: 972 jobs, 407 hours, 17.5 B tokens, October to 1 December 2026; no run, no model). A job = one prompt he typed and
everything done until his next one. Every assumption taken in the kit's favour, so each share is an upper bound:

| | share of jobs | share of active time |
|---|---|---|
| wrote no file (questions, reading, reviews) | 48 % | 12 % |
| wrote one file | 14 % | 10 % |
| could speed up at all (upper bound) | 38 % | 78 % (90 % of tokens) |
| 1.5 times or more (upper bound) | 30 % | 75 % |
| 1.5 times or more **and** ran tests | 10 % | 40 % |
| already ran two or more helpers or sessions at once | 26 % | 69 % |

Its reading: by count of requests the speed-up class is narrow, by time it is where the work is; the check is the narrow
part, so "no check" must be a state of its own, not a pass.

**The document under review** (`docs/program/hypotheses/KIT-ALGORITHM-2026-12-01.md`, 1 December 2026). Status as it
states it: a **hypothesis**; quoted parts cited by source and page, parts marked "[derived here]" are the authors' own
arguments; nothing has run on the kit. Written by two designer sessions (Opus) in turn: the first downloaded the ten
approved sources and read seven and a half of them, then handed over (`HANDOVER-2.md`); the second read the rest and
wrote the document. It says itself that it was not reached by a graph of thoughts (no scored alternatives). No reviewer
has read it yet.

**How work is judged here:** throughput, efficiency, token count, token cost, time taken, quality, hallucinations.
Report tokens, not money. A result must hold for small and large projects, on repositories the kit has never seen.

## 2. The owner's words (verbatim; they outrank this file)

30 November, on who decides: "I would argue that using an LLM, whether it's Fable, Sonnet, or whatever, at runtime to
decide how wide should it go, what it should happen, what should not happen, etc., would be such a good approach to it,
because LLMs hallucinate and they have their own problems, a lot of problems, and we would simply be, it would not be
deterministic, which could compromise our system and have it make mistakes. Since we're building a level of
abstraction, user will not know what's going on. Okay, so what we should be going for is a very good algorithm, some
sort of algorithm that decides it for us. We will use no tokens. It will be fast enough if we use Rust or some fast
language, and we test it and make it so etc., etc. Pretty sure there are algorithms out there. There is research on
this, or like learning university lectures, etc., etc., that do cover this stuff, how to decide and make these things.
We could explore that route as well, and minimize LLM involvement where we need deterministic outputs. Okay, not
everywhere, specifically where having non-deterministic outputs gives us considerable damage and bad results." (By
"would be such a good approach" he means it would not be.)

30 November, the goal: "The whole point is to take effort off of the user and run it properly while not wasting tokens
and having a very considerable amount of speed up. And if that is not being achieved, that would be disappointing. And
if it is only achievable in very specific scenarios, then it's even more unacceptable and not good from that regard."

1 December: "We have to minimize the wrong situation. Like, for example, Dijkstra's algorithm, although expensive and
long to run, is never wrong when computing the shortest path if the inputs are correct. So if that's the same case
you're talking about the inputs being correct into the algorithm, we have to work on those inputs so that they're as
good as possible. And the second part, you're right. The wrong guesses should be cheap, and we should be able to revert
back to the previous state such that we can correct those wrong guesses instead of going through a whole session and
finding out later that is the most expensive wrong part."

1 December, after reading round 1's result: "a set of rules isnt really a algo???" and "i also heard loops are outdated
but regardless i have doubt in the final result use fable 5.2 extra and have it adversarially review and analyse our
work and lets see where that goes".

1 December, after round 1's reviews, the direction of this round: "We need a sort of a generalizable algorithm that is
consistent across all cases, like if not all cases, most cases, as algorithm analysis and design usually is. I think you
should also focus on that, learning that field as well, so that you can use algorithm design and analysis along with
parallel processing, multi-core, all of that stuff, so that you're able to actually use established use a good algorithm
which we can fine tune towards this specific use case. Understood? I think that's what we're missing here. That's the
direction that would fix our mistakes. And am I being clear here? And don't take me as a source of truth. Like,
actually review my opinion here." After a review of it and a proposed order of work he said: "Yes, go ahead". That order
was written by the session and approved by him (`HANDOVER.md` section 1); it ends, in the session's words: "'Consistent' means a guarantee on every job (never much worse than one
session, near the best possible), not speed-up on every job. Constants are set from measurements, never by sweeps over
forms."

1 December, asking for this review: "Okay, give me a proper handoff in an MD file while also simultaneously running
another Fable refute on it, so that we have we can pressure test and like go through different models on this thing to
discover if we're messing up somewhere or something, etc."

## 3. Words used

- **Main line M**: the sequence of published revisions M_0 (the job's base), M_1, ...; **publish** = the dispatcher's
  one write to it, by compare-and-set on the expected parent.
- **Dispatcher**: the program (not a model) that runs the algorithm.
- **Item**: one piece of the job's work (a failing test or issue of a list; a part of a free-text plan).
- **Unit**: a contiguous range of items held by one session, with a base, **targets** T(u) (test ids, pinned by the
  content hash of their files), predecessors, a status and two **credits** (time and tokens since its last promotion).
- **Holder** H: the first unit, the whole job run as one normal session. **Promotion**: moving the later half of a
  holder's unstarted items to a new unit (heartbeat scheduling's word).
- **Obligations** K: the test ids that must pass on the main line; K_0 = what passes at the base.
- **Check run**: a full run of the project's test command on the exact tree that would be published. **Check window**
  c_w: how many check runs may go at once (testing ahead, as in the Zuul merge queue); c_max its ceiling.
- **Save point**: an item commit by a session. **Rework R**: work that only concurrency causes (failed checks, rebases,
  duplicate work), on both clocks. **Job-stop**: a flag that stops new starts for the whole job.
- **k, τ, N**: τ = the measured cost of one promotion; a promotion needs credit at least N = k·τ; k = 1 on day one.
- **w, s, W, C, OPT**: one session's work on the job; the span (longest chain) of the fully split job; the total
  stage-1 work of the run; the job's end (makespan); the best schedule of the same runs.
- **m**: the number of workers, from the width rule recorded as r57-0414 (the smallest number over memory, processor,
  token windows and the check).
- **F1 to F19, W1 to W8**: round 1's Fable findings and wording notes; **Codex 1 to 4**: Codex's findings.

## 4. The algorithm in brief (the appendix has the document's own text)

**The formal model** (section 1). A job is an online, non-clairvoyant two-stage flexible flow shop,
FF2(Pm, 1) | r_j, prec | Cmax in Pinedo's notation (source 06 p10): stage 1 is m identical workers (model sessions in
their own copies) on which a unit's duration is unknown until it ends (Sgall's "unknown running times", source 04 p3);
stage 2 is one serial landing check of time S. Units have precedence (a successor starts only on a published
predecessor) and may be released during the run (a landing reveals a new failure; the owner adds an item). A unit that
fails its check returns to stage 1 as a new run. Objective: makespan; work (time and tokens) is a second cost. The solo
reference is the same job done by one session: work w (w_t in time, w_k in tokens), time T_solo ≥ w_t.

**The established class it maps to** (section 1.6). Placement = list scheduling with unknown running times (Graham,
Sgall: 2 - 1/m competitive with release times and precedence, and no deterministic algorithm beats it). The split =
granularity control by heartbeat scheduling (source 07). The landing = concurrency control with recovery (recoverable,
cascadeless, strict executions, source 08), run as a dependent pipeline that tests ahead (source 09). A stuck unit = a
Las Vegas run restarted by Luby's universal series (source 10). The document says the reading gives no bound for
FF2(Pm, 1) with unknown stage-1 times and derives one.

**The invariants** (section 1.5), claimed to hold after every event (lemma 1):
- I1, obligations: every published M_i ran and passed every id in K_i; K never loses an id except one shown flaky (two
  outcomes on one tree), which goes to the report's unverified list; a candidate behind others also owes their targets.
- I2, recoverable and cascadeless landings: every session reads only published revisions (its base and any rebase);
  speculative trees exist only inside the check queue; nothing is reported done before it is published.
- I3, completeness made visible: at the close every requested outcome is verified (its tests pass on the final M) or
  listed unverified with a reason, and every sentence of the request is cited by an outcome or listed as not covered.
- I4, the unit list follows the facts: after each publication every unit whose targets all pass is closed (running ones
  stopped), and no candidate is published whose targets already passed without it.

**The event-driven procedure** (section 2). One state; six events in a fixed order for equal time stamps (check
finished; unit finished; unit stopped; a resource line crossed; owner input; save point or tool-call tick), within one
kind by unit age; one handler each; after each batch of same-stamp events a **Dispatch** step runs once:
1. Check: while fewer than c_w check runs go and a queued item has none, merge it onto M plus the items ahead (git, the
   actual trees); a text conflict counts as a failed check; else start its run.
2. Placement: while a worker is free and a unit is ready, start the oldest ready unit in a fresh session at base M.
3. Promotion: when a worker is free and nothing is ready, a running holder whose credits reach k·τ on both clocks, with
   at least two unstarted items whose predecessors are published, a start that fits every window, job-stop off and
   R ≤ (work done)/k, gives the later half of its unstarted items to a new unit. A free-text holder is first asked for
   its plan (outcomes citing the request, parts with acceptance tests that fail on M, predecessors), whose tests are
   published through the check.

A check run that ends reruns its failed ids once (two outcomes on one tree = flaky, out of K); the item passes if every
id in K, in the targets of the items ahead and in its own targets ran and passed, no pinned target file changed, and
its targets did not already pass on the tree ahead (else its unit is closed). The head that passes is published; units
whose targets now pass are closed; a unit is released for each failing target with a new signature (list jobs); the
window grows by 1. A failure drops the item, makes its unit ready again (fresh session, base M, the redo counted in
R), restarts the runs behind it without it, and halves the window. A unit is stuck if a save point repeats an earlier
(tree, passing targets, failure signature) or its tokens since its last new best exceed t0·L(i), with L Luby's series
1, 1, 2, 1, 1, 2, 4, ...; it restarts fresh from its last best save point; two equal stop signatures set job-stop. The
model still decides three things only: each unit's work, the plan of a free-text job at its first heartbeat, and each
rebase after a text conflict.

**The bounds**, with what each assumes and whether it is quoted or derived (section 3):

| result | statement | quoted or derived | what it assumes (as the document states it) |
|---|---|---|---|
| Theorem A, work | W_t ≤ (1 + 1/k)·w_t + R_t and W_k ≤ (1 + 1/k)·w_k + R_k | quoted mechanism: heartbeat Theorem 2 (07 p6), work ≤ (1 + τ/N)·work(sequential); the two-clock kit form is the document's own (section 0 cites it as the source's theorem) | assumption H1, not in the source and not measured: an item costs a helper no more, beyond τ, than it would cost the holder; τ measured to include the helper's start and reading |
| Theorem B, against one session | C ≤ (1 + 1/k)·T_solo + S + R_t for a job with no releases; at k = 1 twice one session plus one check run plus R; a job that never earns a promotion costs exactly one session | derived here | some worker or the check is busy at every instant before the end; each landing's check run charged to its promotion (τ_time includes one S), failed runs to R |
| Theorem C, against the best schedule | C ≤ W/m + (1 - 1/m)·P + r + B ≤ 3·OPT (P the chain's stage-1 time, r its release, B the check's busy time in the chain's check phases); OPT = the best schedule of the same realised runs, reworks and restarts included | derived here; the chain step is Graham's (05 p1567-1568) and Sgall's (04 p8) | greedy at both stages (lemma 2: no worker free while a unit is ready, the check never idle while an item waits); with c > 1 check runs at once, the runs do not slow each other (c_max set from the base run for that reason) |
| Lower bound | no deterministic rule that does not know unit lengths beats 2 - 1/m (S → 0 reduces the kit to that problem); the document concludes the gap to the best possible guarantee is at most a factor 1.5 | quoted: Sgall Theorem 5 (04 p20); the conclusion is the document's | whether 3 can be lowered for FF2(Pm, 1) is not known from the reading |
| Theorem D, span | C ≤ (1 + 1/k)·w_t/m + (1 + k)·s + r + B (+ R_t) | quoted mechanism: heartbeat Theorem 3 (07 p6-7), which "critically relies" on promoting the oldest frame; the kit form is "a sketch, not a proof" (the document's words) | promotion here also waits for a free worker and the fit test |
| choice k = 1 | minimax of theorems B and D against T* = max(w_t/m, s): worst ratio 4 at k = 1 for m ≥ 3; k = √x when slackness x = w_t/(m·s) > 1; "measurements can only raise k from 1, never lower it" | derived here, likened to ski rental's break-even (03) | the bounds of B and D |
| restarts | Luby Theorem 5 (10 p9): within 192·ℓ(log ℓ + 5) of the best cutoff for every distribution; Theorem 7 (p11): no universal strategy beats (1/8)·ℓ log ℓ | quoted; the kit's use is a hypothesis | Luby assumes independent restarts from the beginning and a black box; the kit restarts the same model and brief from a save point and has progress facts; job-stop guards a common cause |
| Lemmas 1 and 2 | the invariants hold after every event; greedy at both stages | derived here | the handlers as written |

**What the document says it cannot guarantee** (section 0): the rework R (clashes in meaning, rebases, duplicate work
in flight), measured and capped by a stop rule, never bounded in advance; a plan that leaves part of the request out
(made visible, not proven complete); a clash that no test sees; independence of restarts.

**Whom it serves** (section 0, measured by the designer from the owner's transcripts): of his 972 jobs, 34 % (78 % of
active time) write two or more files and pass the first heartbeat with a 1-second check; 26 % (75 % of time) with a
596-second check. Every other job runs as exactly one session with nothing added.

**Day-one constants** (section 4; measured on 1 December from the owner's transcripts on this PC: 1,474 helper
transcripts and the 972 jobs; each replaced by the kit's own first measurement in the repository at hand):
- S, one check run: this job's base run (needed anyway for K_0).
- τ_time = 4.2 s (helper start, median of 908) + 210 s (helper time to its first write, median of 1,085) + S.
- τ_tok = 1.26 M tokens (tokens a helper spends before its first write, median of 1,085; p25 0.44 M, p75 2.95 M; 15
  calls). The 59,000 tokens of round 1 are only a helper's first call.
- k = 1 (the minimax choice); raised to √x once the kit's logs give a job class's slackness x > 1.
- m from the width rule r57-0414; its check term c·Z/S' + 1 once Z and S' are measured in the job.
- Z, a unit's length: 341 s (a writing helper's life, median of 1,085; p90 1,520 s).
- c_max: free memory over the test command's peak memory, capped by threads; c_w starts at c_max, +1 per publication,
  halved per failure, at least 1 (Zuul's window rule).
- t0, Luby's unit: 10.9 M tokens (a writing helper's total tokens, p90 of 1,085; median 2.76 M), so nine in ten healthy
  runs are never cut in their first run.
- job-stop at 2 equal stop signatures; no further promotion once R > (work done)/k.
- Stated checks: the two clocks agree (τ_tok/τ_time ≈ 5,900 tokens a second against a helper's own 6,860); with S of
  120 to 596 s and Z = 341 s the check saturates at about 1.6 to 3.8 workers per check run; one promotion costs about
  1.26 M tokens and 3.6 minutes plus S; a median large job (14.2 M tokens, 40 minutes, 369 jobs) split into four pays
  about 3.8 M tokens (27 %), inside the bound of 100 %.

**What it says would refute it** (section 6): a replay of the handlers on recorded events that holds a worker idle while
a unit is ready, or publishes a tree on which an obligation did not run and pass; on real jobs, measured work above
(1 + 1/k)·w + R (H1 false), or time above theorem C's bound on the realised runs. Not measured: R on model units; H1;
the independence of restarts; the share of free-text jobs whose plans can be given testable parts; the flaky share;
how much testing ahead the machine carries. Not tested: a second repository, other languages and test runners,
projects without a test command, the Mac projects of the kit's evaluation.

## 5. Round 1's findings: what the document claims (its section 5, stated as it is)

| finding (round 1, in short) | the document's verdict | its answer, in short |
|---|---|---|
| F1 the speed-up is narrow (large lists with failing checks and little shared code) | partly | counted: 34 % of jobs, 78 % of time can split at all; 10 % / 40 % have tests a check can use; nothing added to the rest; holder-written acceptance tests widen the class; the share that gains is not measured |
| F2 what the units are is decided by nobody (frame grouping as a hard merge; the free-text plan by one model call; a unit whose target another landing fixed still lands) | partly | list items are the units, split only by the heartbeat; free-text plan by the holder, made auditable by I3; I4 closes units whose targets pass; frame groups dropped |
| F3 a set of rules, not an algorithm (22 open points) | answered | one state, six events, a total order, one handler each; each of the 22 points said to be removed or settled (point 21: a failed tool call of the dispatcher is a failed check or a failed start, retried once, then job-stop, not measured) |
| F4 "a missed clash costs at most one save-point interval" is false | answered | no pause, no roll-back; a text clash is found at the merge onto the actual trees and costs the later unit's rebase, "never a discarded branch" |
| F5 the factor 2 is not a property of this scheduler | answered | theorem C, 3·OPT with the check as a second resource, derived; nothing holds a unit back |
| F6 the check term c(S + Z)/S overloads the check | answered | the form c·Z/S' + 1; not needed for the bounds |
| F7 the stop rule says nothing, seldom fires, has no cross-unit stop | partly | progress facts at save points, Luby budget, job-stop; independence of restarts assumed, not met |
| F8 the extra-worker test is off by a factor j + 1 | answered | removed |
| F9 the ski-rental ratio is sound only on a small model; no token version | answered | replaced by heartbeat's work and span bounds, with a token version |
| F10 a landing is final before it is fully checked, so a revert cascades | answered | I2; speculation stays in the queue; "no revert of a published landing is needed by the algorithm" |
| F11 inputs called facts that are not (targets the unit can edit or writes itself, a flaky base, coverage maps) | partly | targets pinned by hash and written by the holder; every expected id must have run; full runs only; flaky by two runs on one tree; free-text acceptance tests are still a model's |
| F12 day one not covered | answered | every constant has a measured value; the base run starts with the holder; width starts narrow by construction |
| F13 save points are not where the design thinks | partly | save point = item commit; credit ticks from tool calls; restarts are fresh sessions; whether the harness's events reach the dispatcher as assumed is not checked against the kit's code |
| F14 the pause rests on an analogy that fails for text | answered | no pause |
| F15 the overlap ranking carries little, overrides the order and can block | answered | dropped |
| F16 tokens: more than the kit it replaces; nothing bounds the total | answered | theorem A in tokens; the free-text plan only after the first heartbeat; R measured, not bounded |
| F17 "deterministic" and the Dijkstra test: the rules are online, only the checks are exact | answered | handlers are a fixed function of events; guarantees are worst-case ratios |
| F18 "loops are outdated" is beside the point; timers should be events | answered | event-driven; the only clock is the credit, read at events |
| F19 better-known methods not used | partly | heartbeat, a dependent pipeline and the restart series used; failure bucketing, fault localisation, speculative merging (Crystal) and build-graph test selection not read and not used |
| W1 to W6, W8 (wording: "a fact triggers", landing order, flaky rerun, order of r57-0416, a misused passage, git calls, where the model is) | answered | each settled by the new procedure |
| W7 (checkpointing free) | n/a | that decision is gone |
| Codex 1 a full suite can pass while an accepted fix is broken (lost obligation; flaky classification; bisection) | answered | I1; each item has its own exact-tree result, so no bisect; provisional (queue) and published (M) separate |
| Codex 2 the roll-back can erase a whole branch; a clash in meaning escapes | partly | no roll-back; the duplicate fix judged on the tree ahead; structural conflicts by merging the actual trees; a clash in meaning no test sees "cannot be answered by this algorithm" |
| Codex 3 the validator can certify a plan that omits the request | partly | I3 and the sentence coverage list make an omission visible; a sentence cited but misread is not caught |
| Codex 4 two faithful dispatchers can decide differently (the paste is cut off) | answered | one handler per event, a total order, no rule needs another's output in a cycle |

**Not answered, by the document's own account:** a clash in meaning that no test sees (Codex 2); a misread request
sentence (Codex 3); independence of restarts (F7); the share of jobs that gains (F1); the methods of F19 it did not read;
whether the harness's events reach the dispatcher as assumed (F13).

## 6. What to attack

Find faults; say what holds only where you tried to break it and failed. The pointers below name places to look; they
are not findings, and each may hold.

1. **Is it one algorithm, with every tie-break fixed?** Write it out yourself as state, events and outputs from the
   appendix's section 2. Where would two faithful implementations decide differently? Places to look:
   - JobStart and Dispatch are handlers but not among the six events. How does the base run's end enter the event
     list, given that it sets K_0, S (inside τ_time) and c_max (where c_w starts)? What do the handlers do before then?
   - The SavePoint handler: which of its lines run on a tool-call tick that commits nothing; who runs a unit's targets
     at each item commit to fill its progress record, and at what cost.
   - Empty target sets: a free-text holder before its plan, and the item that publishes the plan's tests. How do
     "T(x) already passed on the tree ahead" and "close every unit whose targets all pass" read on an empty set?
   - The rounding of c_w/2; which unit is stopped "at the memory floor"; what job-stop does to running units, the
     queue and the job's close; what happens when the compare-and-set fails (someone else commits to the main line).
   - What is redone after a failed check or a text conflict: the handlers say "fresh session, base M" and "its unit
     rebases"; section 5 (F4) says "never a discarded branch". UnitStopped restarts "from its last best save point";
     Dispatch starts every unit "at base M". Which base, and which work survives?
   - Whether a promoted unit is itself a holder (Dispatch step 3 says "each running holder"), and what "work done" is
     in R ≤ (work done)/k.
   - For each "answered" in section 5 (e.g. F3's 22 points), find the line of section 2.3 that does it.
2. **Do the proofs hold? Check every derived step by hand** (appendix section 3):
   - Theorem A: the step "n·k·τ ≤ w on each clock". The credit grows at every SavePoint tick of a unit, from its start;
     τ is measured as a helper's start plus its reading before its first write. Does the credit count only work that
     belongs to w? Is theorem A the source's theorem (as section 0 cites it) or a new one resting on H1?
   - Theorem B: the busy-at-every-instant claim; where the base run, flaky reruns and restarted speculative check runs
     are charged; the step from w_t to T_solo.
   - Theorem C: the four phases and m·C ≤ W + (m - 1)·P + m·B + m·r; each term ≤ OPT, in particular B ≤ ΣS ≤ OPT when
     up to c check runs go at once; m changing at ResourceCrossing; and whether "the best schedule of the same realised
     runs" is a meaningful comparator when the rework runs and their release times are the schedule's own doing. The
     testing-ahead claim "each queue item's result comes no later than under one-at-a-time testing".
   - The lower bound paragraph and section 0 item 3: the gap between 3 and 2 - 1/m for each m; whether a bound against
     the realised runs can be set against Sgall's bound against the instance.
   - Theorem D (a sketch by its own account): does "promote the oldest frame" survive promotions that wait for a free
     worker and a fit test, run "for each running holder, oldest first"? Is "the later half is the oldest frame" what
     07 p5-6 and p8 say?
   - The choice k = 1: redo the minimisation; test "measurements can only raise k from 1, never lower it" on jobs whose
     slackness is below 1; is the link to ski rental's break-even (03) an argument or an analogy?
   - Lemma 1 under the flaky rule: a real regression that fails intermittently; lemma 2 with job-stop set.
3. **Do the sources' assumptions carry over to model sessions?** The table at the end of the appendix's section 3 lists
   them; test each row: heartbeat (a promotion's cost fixed; the promoted branch no dearer than sequentially; credits
   on one processor's clock; a fresh session re-reads); Graham and Sgall (identical machines, no preemption, one
   resource); BHG (transactions read and write data items; serialisability says nothing about meaning, 08 p15); Zuul
   (spare execution contexts that do not slow each other); Luby (independent restarts, a black box). Say for each
   whether the bound then fails or only weakens.
4. **The invariants under concurrent landings, reverts and flaky tests.** Build event sequences: two queue items that
   fix the same test; the head failing after items behind it passed; a flaky test that passes twice on a bad tree; a
   test failing at the base for one reason and after a landing for another (it is not in K: is a regression in it
   seen?); a unit whose correct fix needs a change to its pinned target test file; the owner adding an item mid-run.
   The document says no revert of a published landing is ever needed: find a case where one is.
5. **Inputs that are forecasts called facts** (the owner's "correct inputs"). Sort every input into fact or forecast:
   the targets of a list of issues (who writes them?); the free-text plan, its acceptance tests and its declared
   predecessors (written by the model; I3 lists gaps, it does not prove completeness); "equal" failure signatures
   (test id, error type, top project frames); flaky by two runs; S, τ, Z, t0 as medians or p90s of one owner's
   transcripts on one PC. What does the dispatcher know on day one on an unseen repository, before the base run ends?
6. **Wrong guesses caught late** (his "cheap, reverted early"). Find a wrong guess that costs a whole session or more:
   the free-text plan; acceptance tests that test the wrong thing; a unit going in circles while changing files (no
   state repeats; cut only after t0·L(i) tokens without a new best, t0 = 10.9 M on day one); a failed check that
   sends a unit back to a fresh session; a clash in meaning.
7. **Is "consistent" met?** As defined in the approved order: never much worse than one session, near the best
   possible. Theorem B carries R, which no bound holds; does the promotion guard R ≤ (work done)/k bound it once units
   are running? Set section 0's "whom it serves" (34 % / 78 %, 26 % / 75 %) against section 5's F1 line (10 % of jobs
   / 40 % of time have tests a check can use) and JobStart's rule that a repository without a test command gets one
   session. Does the result meet his 30 November goal ("considerable speed up", not "only in very specific
   scenarios")? Is the serial check the real ceiling (1.6 to 3.8 workers per check run at this repository's suite)?
8. **Tokens.** At k = 1 theorem A allows twice one session's tokens plus R. The document does not say what its token
   clock counts (input re-read at each call, cached reads, output); τ_tok is 1.26 M over 15 calls. Recompute section
   4's "the two clocks agree" (1.26 M / 214 s ≈ 5,900 a second) with τ_time as the table defines it (4.2 s + 210 s +
   S). Count what the rules add against the model-decided kit, which never split: re-reading the range file before
   each item, target runs at save points, the free-text plan call, a fresh session on every restart and redo, repeated
   check runs behind a failure.
9. **Better-known alternatives.** Work-stealing runtimes (heartbeat says it is agnostic to the load balancer, 07 p3);
   merge queues that batch and bisect (Bors, GitHub's) against testing ahead; test selection (Ekstazi; Bazel and Buck
   build graphs) to shorten S, the stated ceiling; failure bucketing and fault localisation; speculative merging
   (Crystal); backup copies of slow tasks (MapReduce, Spark) against restarts; algorithms with predictions (round 1
   used them, this round uses none); deterministic databases (Calvin). Say whether any replaces a decision outright or
   beats a bound here.

## 7. The ten sources (cited by number; pages as cited in the document)

All ten were approved by the owner and downloaded on 1 December 2026 to
`C:\Users\User\Documents\projects\research-runs\kit-algorithm-2026-12-01\sources\`. "Read" is what the reading notes
record; section 7 of the document says "all read in full", the notes give the parts below. Page = PDF page of the copy,
except Graham (journal pages) and the two web pages (section names). For this hand-off, the passages the document and its notes quote at
these places were searched for by script in the extracted text on 1 December, and each was found at the page cited:
Sgall p3, p7-8 (Theorem 1 and its proof), p20 (Theorem 5); BHG p8, p9, p11, p13, p21; heartbeat p3, p6 (Theorems 2 and
3, the oldest frame), p7, p8; Luby p2, p6, p9 (Theorem 5), p11 (Theorem 7, remark c); Pinedo p10, p165, p168; Graham's
chain step at journal page 1568; Karger's ski-rental line; Zuul's "tested one at a time" and window halving. Whether the passages
support the conclusions drawn from them is the reviewer's job.

| no. | material | used for | pages cited | read (per the notes) | copy |
|---|---|---|---|---|---|
| 01 | Wayne, slides for Kleinberg and Tardos, "4. Greedy Algorithms I" | no idle time at one server (exchange argument, observations 1 and 2) | p28, p31-33 | 4.1, 4.2 (p1-37) | 9.5 MB PDF, slide number = page |
| 02 | Wayne, slides "11. Approximation Algorithms" | list scheduling, Graham's 2-approximation, lower bounds on the optimum, LPT | p6-11 | 11.1 load balancing (p1-15) | 6.0 MB PDF |
| 03 | Karger, MIT 6.854 notes 25, "Online Algorithms" (2021 page) | competitive ratio, ski rental's break-even, lower bounds | web page | all | 38 KB HTML |
| 04 | Sgall, "On-Line Scheduling: A Survey" (1998) | unknown running times (p3), list scheduling 2 - 1/m with release times and precedence (Theorem 1, p7-8), lower bound (Theorem 5, p20) | p3, p7-8, p20 | all, p1-32, references not read | 0.35 MB PDF |
| 05 | Graham, "Bounds for Certain Multiprocessing Anomalies", Bell System Technical Journal 45 (1966) 1563-1581 | the chain argument behind theorem C; anomalies | journal p1567-1571 | all, from the archive's OCR text (an image scan; formulas partly lost) | 5.0 MB PDF scan, 19 KB OCR text |
| 06 | Schwiegelshohn, slides after Pinedo's "Scheduling" (2006) | the notation FF2(Pm, 1) (p10); flexible flow shops (p165-166); a single last stage must not idle (p168) | p10, p165-168 | notation p9-13 and flow shops p134-167 of 207 | 1.6 MB PDF |
| 07 | Acar, Charguéraud, Guatto, Rainey and Sieczkowski, "Heartbeat Scheduling: Provable Efficiency for Nested Parallelism", PLDI 2018 | the split rule; work bound (Theorem 2, p6); span bound (Theorem 3, p6-7); oldest frame (p5-7); loops split in half (p8) | p2-3, p5-8 | sections 1 to 4 (p1-8), two columns read in reading order | 0.7 MB PDF |
| 08 | Bernstein, Hadzilacos and Goodman, "Concurrency Control and Recovery in Database Systems" (1987), chapter 1 | recoverable (p7), output deferred (p8), cascadeless (p9), strict (p11), serialisable (p13), order (p15-16), scheduler cannot predict (p20-21) | p7-11, p13-16, p20-21 | chapter 1 (p1-23), by the two sessions in turn | 1.7 MB PDF |
| 09 | Zuul documentation, "Project Gating" | dependent pipeline, testing ahead, the window rule, one frozen state per queue item | sections "Testing in parallel", "Pipeline Window", "Global Repo State" | all | 0.16 MB HTML |
| 10 | Luby, Sinclair and Zuckerman, "Optimal Speedup of Las Vegas Algorithms" (author's copy, February 1993, revised June 1993; published in Information Processing Letters 47, 1993) | the universal restart series (p9), its bound (Theorem 5, p9), the lower bound (Theorem 7, p11), remarks (p6, p11) | p1-11 | all (p1-13) | 0.3 MB PDF, 14 pages |

Not on the reading list, so not used (the document and its background say so): failure bucketing and fault
localisation, speculative merging, build-graph test selection; Graham 1969; the common-server and two-stage hybrid
flow-shop papers (Hall, Potts and Sriskandarajah 2000; Gupta 1988; Lee and Vairaktarakis 1994), which had no open copy.

## 8. Files (for a reviewer with the repository)

- The document: `docs/program/hypotheses/KIT-ALGORITHM-2026-12-01.md`. Read it whole (the appendix below is its
  sections 1 to 4; sections 0, 5, 6 and 7 are summarised above).
- Its reading notes with exact quotes, page by page: `docs/program/hypotheses/KIT-ALGORITHM-2026-12-01.notes.md`.
- Its background, in `research-tree/build/units/kit-algorithm/`: `HANDOVER.md` (the owner's words, the approved order,
  the reading list), `HANDOVER-2.md` (the first designer's state and reasoning), `STEP1-COUNT.md` with its scripts
  `count-jobs.mjs` and `classify.mjs` and their outputs (`jobs.jsonl`, `jobs-classified.jsonl`, `constants.json`,
  `classify.txt`). The scripts behind section 4's constants (210 s, 1.26 M, 341 s, 10.9 M, 2.2) and section 0's 34 %
  and 26 % ran in the designer's scratch folder and are not in the repository; `constants.json` holds only the helper
  start and the test-command times.
- Round 1: the design `docs/program/hypotheses/KIT-DECISION-LAYER-2026-12-01.md`; its reviews
  `research-tree/build/units/kit-decision-layer/REVIEW-FABLE.md` and `REVIEW-CODEX.md` (cut off in finding 4); its
  hand-off `REVIEW-HANDOFF.md` in the same folder. The measured problems: `docs/program/hypotheses/KIT-THROUGHPUT-2026-11-30.md`.
- Records the document leans on: `bash library/lookup.sh -f r57-0414` (the width rule), `r57-0416` (the order of
  starts), `t1-0401` (splitting only unstarted keys), `hc1-0104` (a helper's fixed load).
- The sources and their text: `C:\Users\User\Documents\projects\research-runs\kit-algorithm-2026-12-01\sources\` and
  `..\text\`: `*.sq.txt` with `=== p N ===` page markers; `07-hb.txt` and `08.txt` in reading order with page markers;
  `10-luby.ro.txt` in reading order, one form feed per page; `05-graham-ocr.txt` with the journal's page headers.

## 9. Ground rules and output

- Do not edit the document, the notes, the sources or any record; write only your own report file. With the
  repository: `research-tree/build/units/kit-algorithm/REVIEW-<reviewer>.md`.
- No downloads or web fetches. Knowledge from memory is allowed but marked "from memory, not read"; claims about the
  ten sources cite the page or slide.
- Say for each finding how it was checked: by hand, by script, or from memory.
- Output: a **verdict in three lines** first (does the algorithm hold; what breaks; how sure). Then **findings ranked
  by severity**: breaks the design / breaks a bound / weakens a claim / wording. Each finding: **where** (section,
  handler, theorem or invariant), **what** is wrong, the **counterexample** (an event sequence or numbers), the
  **fix**. Then **what held**: what you tried to break and could not. Then **what you could not check**.

---

## Appendix: the document's sections 1 to 4, word for word

Copied from `docs/program/hypotheses/KIT-ALGORITHM-2026-12-01.md` (lines 38 to 324) on 1 December 2026 by script. The
text is unchanged; only its headings sit one level lower so that they fall under this appendix. References to "section
4", "step 1" and the reviews' finding numbers are the document's own.

### 1. The formal model

#### 1.1 Objects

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

#### 1.2 The machine

- Stage 1: m identical workers (the width from the decision rule r57-0414, smallest over memory, processor, token
  windows and the check). A unit occupies one worker for an unknown time p_u, which includes its start, its reading
  and its own work. A worker is freed when its unit ends (it does not wait for its landing: Fable F6's form).
- Stage 2: the check. One run on tree X takes S (measured at the base run). With testing ahead, up to c runs at once on
  the speculative trees of the queue (source 09). Every check run is a full run of the test command on the exact tree
  that would be published.
- Precedence: v needs u ⇒ v becomes ready only when u is **published** (cascadeless, 1.4 I2). Units released during the
  run (a landing reveals a new failure; the owner adds an item) are successors of the event that revealed them.
- Rework: a candidate that fails its check returns its unit to stage 1 as a new run on the current M.

#### 1.3 The two costs and the objective

Time: the makespan C (the job's end). Work: W, the sum of stage-1 run lengths, counted on two clocks, time and tokens.
"Consistent" (the owner, HANDOVER.md section 1): a guarantee on every job, never much worse than one session in either
cost and near the best possible in time, not speed-up on every job. The solo reference: the same job done by one
session, work w (time w_t, tokens w_k), time T_solo ≥ w_t.

#### 1.4 What is unknown

Sgall's "unknown running times" paradigm (p3): "the running time of a job is unknown until the job finishes; an
on-line algorithm only knows whether a job is still running or not". Also unknown in advance: which files a unit will
change, whether two units clash, the cause behind each failure, the size of the job. The scheduler is in the position
BHG give theirs (p21): it "can predict neither the operations that will be submitted in the future nor the relative
order in which these operations will be submitted".

#### 1.5 The invariants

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

#### 1.6 The established class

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

### 2. The algorithm

#### 2.1 State

M, K, fail(M); the units with their status, ranges, bases, pinned targets, credits, progress records and Luby index;
the ready list (oldest first); the check queue (first come, first served) with each item's speculative tree; the
check window c_w; the outcomes; the rework account R (time, tokens); the job-stop flag; the measured constants.

#### 2.2 Events and their total order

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

#### 2.3 Handlers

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

#### 2.4 Where the model still decides (Fable W8)

The work of each unit; the plan of a free-text job at its first heartbeat (what the parts are, their acceptance tests,
the outcome list); each rebase after a text conflict. Never: when to split, where a unit runs, which lands, what is
accepted, when a unit stops.

### 3. Proofs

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

### 4. Day-one constants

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
