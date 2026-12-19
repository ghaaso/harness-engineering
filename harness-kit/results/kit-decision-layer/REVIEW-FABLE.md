# Adversarial review of the Harness Kit's decision layer (Fable, 1 December 2026)

Reviewer: one Fable session at extra-high effort, alone, no helpers, no web. Job: refute (kd1-0001).
Read in full: the design (`docs/program/hypotheses/KIT-DECISION-LAYER-2026-12-01.md`), the hand-off
(`REVIEW-HANDOFF.md`), the reading notes, the analysis (`KIT-THROUGHPUT-2026-11-30.md`).
Opened at the page: source 01 (slides 16, 29), 02 (slides 4-8, 15-28), 03 (p2), 04 (p2-4, p6), 06 (p20, p28),
07 (slides 40-46), 09 (slides 13-14, 25), 10 (p4, p7, p9). Records opened: r57-0414, r57-0415, r57-0416, r57-0312,
r57-0170, w1-0331, w1-0400, w1-0403, w1-0405, c1-0300, c1-0403, hc1-0104, t1-0108, t7-0100, a1-0340, r58-0300, kd1-0400.
Arithmetic redone by hand and by a short script (a grid over δ, λ and job size). Nothing was run on the kit.
"[memory]" marks knowledge from memory, not read here.

## Verdict

1. **Does it hold?** The frame holds and I could not break it: a script steers, each unit has its own branch, git
   undoes, tests judge, the model only does a unit's work. The design as written does not hold: it is a set of rules
   with gaps, not yet one algorithm; none of its bounds is a bound on the system it describes; and the claim of
   broad speed-up does not follow from anything in it.
2. **What breaks.** Three bounds are wrong as stated (D5's "one save-point interval", D2's "below saturation", D1's
   extra-worker test), two are empty or apply to a different machine (D7's "twice the budget", D3's "factor 2"), and
   D1's ratio is right only as arithmetic on a small model in time, with no version in tokens. The choice with the
   most effect, what the units are, is not decided by the layer at all and has no fact behind it. Several inputs
   called facts are forecasts or can be changed by the unit they judge.
3. **How sure.** High on the arithmetic and the logic (checked twice, sources opened at the page). Medium on how the
   harness behaves (hook events, session resume), which is from knowledge of the harness and not from the kit's code.
   No size of any effect is known: nothing has run, here or in the design.

## The nine questions, in one line each

| # | question | answer | findings |
|---|---|---|---|
| 1 | Is it an algorithm? | Not yet. D1 and D3 name algorithms; the rest are rules. At least 20 points are left open and two pairs of decisions depend on each other. It can be written as one procedure, but the open points are design choices, not details. | F3 |
| 2 | Do the proofs carry over? | D1: the arithmetic holds in its model, in time only. D3: for a machine the kit is not. D2, D5: wrong as stated. D7: says nothing. D6: carries over. | F4 to F9, table below |
| 3 | Do the pieces hold together? | No. D4's hold-back and D5's pauses undo D3's bound; D5's pauses can turn a parallel run into a serial one; D2's width overloads D8's check; nothing stops a fault that hits every unit at once. | F4, F5, F6, F7 |
| 4 | Inputs | Nine "facts" are forecasts, assumptions or can be altered by the unit. On day one D1 has no value for b before the first split. | F2, F11, F12 |
| 5 | A wrong guess caught late | Eight cases, six of them cost a whole unit or more. | F4, F7, F10, list in F11 |
| 6 | Broad speed-up? | No. Lists whose items already have failing checks, large enough, with little shared code. The check is the ceiling for short units; ready work and shared files for long ones. The share of real jobs is not known and can be counted. | F1 |
| 7 | Tokens | With the token price at zero every split spends more tokens than one session except on the largest jobs; retries, fresh resumes and requeues add to it; no bound covers tokens. | F9, F16 |
| 8 | Alternatives missed | None replaces the whole layer. Five replace or repair one decision each. | F19 |
| 9 | "Loops are outdated" | Beside the point for the dispatcher: decisions must wait for facts that arrive during the run. Where the design does poll on a timer (D7, D1) an event at each save point is better. | F18 |

## What each bound assumes, and what model sessions do to it

| bound | what the source assumes | where sessions differ | result |
|---|---|---|---|
| D1, (1 + 1/λ) | 04 p3-4: rent is 1 a day, buying costs b once and all later days are free, the only unknown is the number of days, the cost is one number | after "buying" work still costs (handled by δ); δ comes from a lower bound, not from what a schedule reaches; b grows with workers and units; work done alone is not handed over whole; tokens are a second cost with a rising rent; a split can make the rest dearer than working alone | holds as arithmetic in time (my check, tighter: 1 + δ/λ); no token version; unbounded if the split saves nothing |
| D3, W/p + D | 02 slides 15-25: a pebble game: every node takes one round, p is fixed, the graph is known and fixed, a ready node can always be placed, nothing else is scarce | width changes at every event; the single check is a second scarce thing; D4 and reservations hold ready units back; D5 adds edges while the run goes | the factor 2 is not shown for this scheduler |
| D2, c(S + Z)/S | c1-0300 (Denning and Buzen): each terminal waits for its answer before thinking again | a worker is freed when its unit finishes and takes the next one | the term is too wide by (S + Z)/Z |
| D5, one interval | 07, 09: a conflict makes work invalid; detection at each access | a text clash exists only after the second writer writes; the roll-back goes to the first touch of the file | false in one of the two orders |
| D6, save always | 10 p2-4: a checkpoint holds the whole state, failure is seen at once, recovery is a fixed cost | the save holds files, not the session's memory; failure is not seen | the conclusion (save often) carries over; "verified" does not (F13) |
| D7, twice the budget | 03 p2: each probe of the search gives an exact answer (smaller or larger) | no probe tells whether a unit will finish | true by construction, says nothing |
| D8, serial order | 08 slide 29: each transaction keeps the data consistent; 09: validation ends before the write | the base is not consistent (tests fail); a landing can be reverted after later units build on it | the order holds for text only; the revert cascades (F10) |

## Findings

### Breaks the design

**F1. The speed-up is narrow, and the design's own rules say so.** Where: section 1 ("Why this gives speed-up broadly
and not in narrow cases"), D1, section 5.
- The split rule gives no gain below twice its trigger and makes jobs between x* and 2x* slower than one session.
  Computed with the design's formulas, 4 workers (δ = 0.75), no forecast: a job of 1.01 x* takes 1.72 times one
  session; break-even is at 2 x*; twice as fast needs 6 x* (splitting at once would reach it at 3 x*). "Small jobs
  pay nothing" is true only below x*.
- x* is not small. The design puts the extra landings in b. For 8 units, taking it at its word: with the 120-second
  check b is at least 14 minutes, x* at least 19 minutes, so no gain under about 37 minutes of solo work; with the
  596-second suite, no gain under about 3 hours. (Illustration from the design's own figures; nothing measured.)
- A unit needs a check that already exists and fails at the base (the plan validator, "the place of the model").
  A feature, a refactor or an issue without a test has none, so the plan fails and "the job runs as one session".
  That is most free-text work. The design concedes it in section 5, against its own section 1.
- For lists, the units are assumed independent. Lists of failing tests are not (F2).
- The analysis it builds on records that on the bench refusing to split was right and only the largest job was
  cheaper with helpers. On that evidence the layer's value is that it does no harm.
- The ceiling: each landing needs the one check. Units of 20 minutes: about 2 workers at 596 s, 10 at 120 s (Z/S).
  Source 09 slide 25 lists this itself: "Validation/Write phase bottlenecks."
What is left is: large lists whose items come with failing checks and share little code. That is the "very specific
scenarios" the owner called unacceptable. Fix: say so; count, from the owner's own session history, what share of
his jobs is in that class before anything is built (a count on transcripts, no run); put the effort on what widens
the class: a first unit that writes the failing checks, interfaces first (the analysis, section 3: ready units went
from 3 to 7), a shorter check.

**F2. What the units are is decided by nobody, and that choice fixes everything after it.** Where: D4 hard edges,
"the place of the model", the analysis section 7.
- Lists: "each item is a unit", merged when two failing tests share the deepest project frame. That merge is a
  forecast ("they will most likely be fixed by one change", reasoned here, not from a source) used as a hard edge,
  against the design's own shape (a forecast never blocks). Counterexamples: a shared helper or fixture is the
  deepest frame of fifty unrelated failures, so they become one serial unit; an assertion in the test body is the
  deepest frame of each test, so one cause in ten tests stays ten units; a test that fails at fault A and, once A
  is fixed, at fault B shows only A at the base, so its unit either fixes B as well (double work with B's unit) or
  cannot pass (stuck). A single session handles all three by fixing one cause and running the tests again.
- Free text: one model call names the units, their checks and their dependencies. The validator checks form only
  (files exist, checks fail at the base, no cycle). A plan that leaves out part of the request, or cuts it badly,
  passes; D8 then reports every unit done. So the model still decides "what should happen", the thing the owner
  wanted out of its hands, and no fact catches it.
- A running unit whose target test has been fixed by another landing is not stopped, and D8 rule (1) accepts its
  change, because the target passes. Only the paused path tests for this. Redundant or harmful second fixes land.
Fix: make the unit list a result of facts, re-derived after every landing: run the remaining target tests on the new
main line, close units whose target passes (running ones too), and accept a landing only if its target fails on the
main line without it. Group failures by a standard method instead of one frame (F19) and use the groups to choose
what starts first, not as a hard merge. For free text the whole-job check must come from outside the plan.

**F3. It is a set of rules, not yet an algorithm.** Where: the whole of section 2. The owner's remark is right.
Two implementations would decide differently at each of these points:
1. D1 needs p from D2; D2 needs D1's extra-worker test and the ready set, which before the split is one unit.
2. D3 depends on D4 and D4 on D3; four ordering rules (D1 largest piece first, D3 longest path first, D4 no overlap
   first, reservations) with no stated precedence.
3. D5: "landing order by start time". If literal, a finished unit waits for every older one; if not, who is "earlier"
   is unknown when the clash is found.
4. D5: whether the pause discards the later unit's work after its first change to the file (D4's cost line says yes,
   section 1's table says no).
5. D5: what the paused unit does if the earlier one never lands (stopped by D7, handed back).
6. D5: resume in the same session or a fresh one; who writes the "short brief".
7. D5/D8: whether a model resolving a rebase holds the check or not.
8. D6: what a "turn" is (F13); what "where cheap" means for the verified mark.
9. D7: the unit's "kind"; budgets counted from the start or added; time or tokens when they disagree.
10. D7: when two failure outputs are "unchanged" (timings, addresses, order differ between runs).
11. D7: the unit's cap is never given a value; r57-0414's cap ends a session with a successor, not the unit.
12. D7: the "next model" when the unit is already on the last route.
13. D8: batch size; "whenever the check is idle".
14. D8: the target tests of an issue that has none.
15. D8: "rerun once on M": on the main line alone this cannot tell a flaky test from a regression (W3).
16. D8: when the coverage map is renewed.
17. D4: "the project's own code" (is test code in it?); languages whose failures carry no frames.
18. D4: the cut that makes P(u) a set; the share of commits that makes a file hot; how a model's edit to a registry is
    "reshaped" by a rule.
19. D2: which form of the check term (F6); the number of check slots c; rounding.
20. D1: who goes on working after the split, what "remains" when the solo session is in the middle of something, how
    λ is fitted (which jobs, how few are enough), what x* is when δ is zero.
21. Any step when the layer's own tool fails (a git call, the coverage run, the test runner).
22. The order of two events that arrive together.
Fix: one state (units and their status, the main line, the failing set, the logs), a fixed list of events with a
total order, one function per event, every constant named with its day-one value. Then it can be replayed against
recorded events and small cases can be checked exhaustively, as was done for the research tree.

### Breaks a bound

**F4. D5: "a missed clash costs at most one save-point interval" is false.** Where: D5, section 1 table, section 5.
A text clash exists only once both units have written. Example: the later unit B changes file f in its 3rd turn; the
older unit A changes the same lines in its 20th turn, when B is in its 30th. Nothing can be seen before A writes. B is
then sent back to "its last save point before it first changed the clashing file": 28 turns lost, not one. The bound
holds only in the other order (A wrote first). After that B waits until A has landed, which can be hours, and the
rebase is model work with no bound. Chains: with k units on one file that is not on the hot list, older-first
pausing makes each wait for the one before, so the run becomes serial plus k - 1 resumes, where lazy handling would
have finished all in parallel and paid k - 1 small merges at landing. Fix: state the loss as "the later unit's work
since it first changed the file, plus the wait"; pick the unit to hold by work at risk, not by age; or do not pause
(F14).

**F5. D3: the factor 2 is not a property of this scheduler.** Where: D3 "the key property", section 1, section 5.
The proof (02 slides 15-25) is for unit-time nodes on a fixed number of workers, a fixed graph, greedy placement and
nothing else scarce. Unequal lengths without preemption are fine (Graham's bound has the same form [memory]). The
rest is not:
- Not greedy: D4's product rule and D3's reservations hold ready units back while workers are free.
- The graph changes: every D5 pause adds an edge, so D grows during the run (F4's chain: D becomes W).
- A second scarce thing: k units of work Z on k workers with check time S finish at Z + kS; W/p + D says 2Z. With
  k = 8 and S = Z/2 that is 5Z against 2Z. The design's own lower bound (section 2) has the kS term; the factor 2 is
  taken against a bound without it. With extra scarce resources list scheduling loses its factor 2 in general
  (Garey and Graham 1975 [memory]).
- Section 5 says redo "adds to W". A pause adds to D, which is the term that matters.
Also the bound compares the schedule with the best schedule of the same units, not with one session; a split whose
units carry large fixed costs is within 2 of its own bound and still slower than not splitting. Fix: claim only
"no worker idles while a unit may start", list every rule that breaks even that, and measure.

**F6. D2: the check term overloads the check.** Where: D2, "the minimum keeps every resource below its saturation
point". c(S + Z)/S is the form for a worker that waits for its landing. In this design a worker is freed when its
unit finishes (D3: "whenever a worker is free and a unit is ready, one starts"), so landings arrive at N/Z and the
check serves 1/S: it saturates at cZ/S. r57-0414 gives both forms ("S + Z if it waits, Z if it goes on"), and D8's
own figure ("units shorter than 10N minutes", w1-0405) is the Z/S form. At the design's width the check is asked for
(S + Z)/Z times what it can do: 1.5 times with 596 s and 20-minute units (width 3, capacity 2), so the queue grows
without limit; 1.1 times at 120 s. Also not counted in S: the base run, the coverage run, target-test runs at
check-ins and after rebases, flaky reruns, the batch's full suite, bisects. Fix: cZ/S', S' being all check time per
landed unit, measured.

**F7. D7: the stop bound says nothing and the test seldom fires.** Where: D7 algorithm and bound.
- "Waste at most twice the budget at which it stops" is true of any doubling series. Against the moment progress
  ended it is worse: a unit that stops making progress at time t is stopped as late as 4t (script: stuck at 2.01 f,
  stopped at 8 f). Stuck from the start: 2f, then the retry's 2f on a dearer model, so 4f and two starts for nothing.
- The test needs the net diff between two check-ins to be empty. A session going in circles keeps editing; its files
  are almost never byte-for-byte where they were. Then the only stop is the cap, which has no value in the design.
- The quote from 03 is a search where every probe answers exactly; here no probe says whether the unit will finish.
- No rule looks across units. A fault that hits all of them (packages missing in the copies, the base broken) runs
  p units to their caps, twice. Source 10 p9 says failures come in "cascade failures", against independence; the
  notes have it, the design does not use it. This is the owner's "finding out later" at the size of the whole job.
Fix: at every save point record three facts: which target tests pass, the failure's signature (test, error type, top
project frames), the tree's hash. Stuck means a state seen before, or no new best over a budget. Give the cap a
formula. Add a job-level stop: the same signature in n units stops new starts. For when to restart a session whose
length is random, the standard answer is the restart series of Luby, Sinclair and Zuckerman (1993) [memory].

**F8. D1: the extra-worker test is off by a factor j + 1, and has no meaning in tokens.** Where: D1, third bullet.
The start of worker j + 1 runs beside the others, so the job ends at (Q + s)/(j + 1), not Q/(j + 1) + s. One more
worker pays as soon as Q > j s. The design asks Q > j(j + 1)s: at 4 workers five times too much queued work, at 8
nine times. In tokens a worker saves nothing, so the same test never adds one. Q has no day-one value. Fix: Q > j s
in time; under a binding window, a separate test (does the fixed load fit, r57-0414).

**F9. D1: the ratio is sound arithmetic on a model that leaves out what decides the case.** Where: D1.
Checked: with cost t + b + (x - t)(1 - δ) the worst ratio is 1 + δ/λ, inside the claimed 1 + 1/λ; (1 + λ) on the
right side of x*; 1 + δ without a forecast. No violation on the grid. What the model leaves out:
- It bounds the cost against the better of two fixed options (alone, or the same split at once), not against the
  best run. And the bound allows the known failure: λ = 1/3 allows 4 times one session, the clinic job's figure.
- δ = 1 - max(1/p, D/W) is the lower bound of 02 slide 23. A greedy schedule only promises 1/p + D/W (slide 24). At
  p = 2 and D/W = 1/2 the design assumes half the time saved and the proof promises none. x* is then too low.
- b is not fixed: it has p starts and k landings in it and shrinks as solo work goes on. It also leaves out the
  base's full run and the per-test coverage run, both needed before any split.
- Work done alone is assumed to count in full. The solo session's reading does not pass to the helpers (the
  analysis: each helper re-reads), and "what remains" is defined only if the solo session works item by item and
  commits per item, which is not "exactly as one session".
- If a split makes the rest dearer than working alone (true in tokens for all but the largest jobs; true in time
  when the check queues or units clash), the loss grows with the job and nothing in D1 takes the split back.
- Tokens: "the same rule runs in tokens" is asserted, not derived. The rent rises with each call and δ is not
  defined. There is no bound in tokens.
Fix: keep the rule, drop the word "proven" for anything but the small model; derive the token version or say there is
none; let D2 narrow to one worker when the measured saving of this job's split is negative.

**F10. D8: a landing is final before it is fully checked, so a revert cascades.** Where: D8, D6 ("undo of a landing is
a revert commit"). Units that start or rebase after a landing are built on it. If the batch's full suite later blames
it, the revert removes code those units used: the revert may not apply, and they must be redone too. In database
terms the schedule is not recoverable [memory]; 09's validation ends before the write. "One bisect, one revert, one
unit redone" is the best case. Also: the selected set is empty when a unit changes only files no test covers (new
files, configuration), so it lands on its target tests alone; a bisect costs about log2 of the batch in full suites
and assumes one culprit and steady tests. Fix: batch the acceptance itself (test the waiting units merged, bisect on
failure, as merge queues do), or mark landings since the last full run provisional and start no unit on them.

### Weakens a claim

**F11. Inputs called facts that are not.** Where: every "Inputs" paragraph; question 4.
- Target tests: the unit can edit, skip or delete them. Nothing pins them to the base's version.
- Target tests of an issue: written by the unit's own model, which then judges itself (t7-0100: 35 % of done claims
  were contradicted).
- "Dependencies: fact for lists (none)": an assumption.
- Same frame, same fix: a forecast (F2).
- F(M) from one run: flaky tests are in it by chance. Tests in F(M) cannot show a regression; with many failing tests
  at the base, much of the suite is blind. A subset run is compared with a full run, so order-dependent tests differ.
- C(u) for a failing test stops where the test fails; for an import error it is empty. The map is stale after the
  first landing.
- Hot files from history: a forecast for this job; a file central to this job only is not on the list; a new or
  squashed repository has no history.
- b, S, Z, memory per worker: running means of past values, so forecasts of the next one.
- Coverage per test, stack frames and the import graph exist per language and test runner. On a repository without
  them D4 and D8 lose their inputs; the only fallback named is the full suite at every landing.
Wrong guesses caught late (question 5): a wrong or incomplete plan (never); two units fixing one cause in different
lines (at the second landing, a whole unit); a clash in meaning (at landing, a redo); a regression the selection
missed (at the batch, F10); a fault in the environment (every unit, F7); a unit going in circles (the cap, F7); a fix
that passes by changing or over-fitting the test (never); a wrong turn in the solo phase (no fact at all).

**F12. Day one is not covered.** Where: section 3 ("Every input has a day-one value"). b is "from the first helper
start and the first landing", but x* = b/δ is needed before the first split. No day-one value for Q, the clash rate
in D4's product, the unit's cap, or D7's first check-in on the first repository the kit ever sees. D2 starts without
the check term, so the first job starts wide, its units finish together, and with no coverage map yet each landing
is a full suite: a queue of kS (8 units at 596 s: 80 minutes). "Corrected at the first finish" is too late; started
units cannot be unstarted. Fix: shipped defaults, each replaced by the first measurement; the base run and the
coverage run done during the solo phase; width 2 until the first landing.

**F13. D6: the save points are not where the design thinks.** Where: D6. The harness has an event when a session
stops and one after each tool call, none at the end of each model call [knowledge of the harness, not the kit's
code]. A unit run as a headless session stops once, at its end: then there are no save points inside a unit and D5
becomes late detection. Saving after each tool call gives states in the middle of a change, which the design sets
aside as "noisier". The "verified" mark means only that no text clash was found; it cannot see what does go wrong (a
wrong approach), so 10's remedy is applied in name. Resetting files under a session that is then resumed leaves its
memory of its edits out of step with the files; M5 chooses between resume and fresh start by tokens alone, though
quality and hallucinations are two of the seven measures.

**F14. D5: the choice to pause rests on an analogy that does not hold for text.** Where: "Why pause and not abort",
"Why eager for writes". In the lectures a conflict makes the work invalid. In git a text clash asks for a merge,
often a small one, and the later unit's work is still good. Pausing, rolling back and waiting can cost more than
letting both finish and merging at landing. Agrawal, Carey and Livny's "blocking" is a wait before the conflicting
work, with nothing to redo; this pause comes after it, so it pays both the wait and the redo. The record's own note
on r57-0312 says its second condition "is not obviously met" at 3 to 16 sessions. The quote "give priority to
committing transaction" (07 slide 42) is on the slide for commit-time detection and favours whoever commits first;
the design uses it for eager detection and favours the older unit. Slide 44 gives eager detection "more aborts in
some cases". The one case where a pause saves tokens is the double fix, and F2's fix (close a unit whose target
already passes) handles that without pausing anyone. Fix: detect at save points, as designed; on a text clash tell
the later unit what the other changed, or do nothing and merge at landing; pause only for a measured hot pair.

**F15. D4: the ranking key carries little, yet it overrides D3 and can block.** Where: D4 soft ranking. The design
shows the predictor is useless as a gate (0.59 against a base of 0.584; my recount of the unflagged pairs: 74 to 83
of 210 risky). The same table shows the size of the overlap adds almost nothing: precision goes from 0.59 to 0.63 as
the threshold goes from 1 to 5 shared files (06 p20, Table 3). The design then ranks by that size, lets it reorder
D3's longest-path-first, and holds a unit back by the product rule: that is a forecast blocking, against section 1
("the forecast never blocks"), and it breaks greediness (F5). 06 measured people on tasks of days and counted
"changed a common file", not clashes. Fix: drop the soft layer until M6 shows the key separates clashes for model
units; D5 and D8 work without it.

**F16. Tokens: the layer spends more than the kit it replaces on most split jobs.** Where: D1 "Currency", D5, D7, D8.
While no window binds the token price is zero, so D1 splits for time alone. A split costs k fresh starts at about
59,000 tokens (hc1-0104) and each helper's own reading, and the record says parallel work saves time, not tokens
(`harness-kit/parallel/SPEEDUPS.md`, last section). The model-decided kit never split, so it paid none of this. Added
by the rules: the plan call on every free-text job, whether or not it splits (so small free-text jobs do pay); a
fresh session per resume (D5, D7); the retry on a dearer model; a requeue after a revert; model work at each rebase.
Nothing bounds the total: the D1 ratio is in one currency at a time. The owner asked for both ("not wasting tokens
and ... a very considerable amount of speed up"). Fix: one objective with a stated exchange rate, or a token ceiling
per job as a multiple of the solo forecast, checked at every start.

**F17. "Deterministic" and the Dijkstra test.** The rules are a fixed function of the events, but the events (when a
session finishes, what it changed) come from model sessions and differ run to run. The same job will be steered
differently each time. What can be tested is the function, by replaying recorded events. And the owner's test (never
wrong if the inputs are right) is met only by the checks: git's text merge and the tests. The steering rules are
online rules: with perfect inputs the split rule can still be 2 times off and the order 2 times off. The inputs that
would make them exact (sizes, changed files, causes) do not exist before the work. The design should say this in
those words instead of "a proven bound or an exact check" for every decision.

**F18. "Loops are outdated".** For the dispatcher the remark is beside the point: sizes, changed files and test
results arrive during the run, so the rules must react to events; a schedule fixed at the start needs what is not
known (01 slide 20: static assignment "if the system knows everything"). No model sits in that loop, which is the
point of the design. Two places do poll on a timer: D7's check-ins and D1's clock. Both can be events at save points
(F7), which also removes the doubling series.

**F19. Better-known methods the design did not use.** [all from memory]
- Splitting: heartbeat scheduling (Acar and others, 2018) is the standard form of D1 without a forecast: make a
  parallel task only after a set amount of work, so creation cost stays a fixed share of work. Its bound is in work
  and span and fits better than ski rental. Granularity control with a cost oracle is the form with a forecast.
- Grouping failures (D4): crash-report bucketing by stack similarity over several frames (ReBucket), and fault
  localisation from which files failing tests run and passing tests do not (Tarantula, Ochiai). Both use only the
  base run and coverage, replace the one-frame rule, and also give a better guess of the files to change.
- Landing (D8): merge queues. Bors batches and bisects (the design's batch rule is this, applied to the full suite
  only). Zuul tests each waiting change on top of the ones ahead, in parallel: the standard way past one serial
  check where cores allow. Neither judges against a failing base, so D8's rule is still needed.
- Clashes in meaning (D5): speculative merge with build and tests (Crystal, Brun and others 2011): test the trial
  merge of two units, not only its text.
- Build systems (Bazel, Buck): exact test selection and cached test results where the repository declares its
  graph. Replaces D8's coverage map there; not general.
- Not useful here: Calvin (needs the write sets first; the design says so), learned schedulers (need volume, give no
  bound), speculative copies (the design keeps them off until measured, rightly).
None replaces a decision outright except the grouping method for D4's merge and the restart series for D7's retry.

### Wording

- W1. Section 1's shape ("a fact triggers; a forecast only moves the trigger") is not true of D4's merge, D4's
  product rule, D2's Z, or D1 with a small λ.
- W2. "Landing order by start time" (D5) against "landings one at a time" (D6): say which.
- W3. D8: "rerun once on M". A flaky test is shown by a second run on the same state (the main line with the unit).
- W4. D3 changes the recorded order for units that need only a worker (r57-0416: shortest expected check first)
  and cites that record without saying so.
- W5. D7 cites 10 p7's "half or twice" for stopping units; there it is a way to learn a failure rate from failures
  that are seen at once.
- W6. D5: "each a few milliseconds". Each git call is a new process on Windows; 15 calls per save point are enough
  (the unit against the others), not 120.
- W7. 10 p4's "checkpoint all the time if checkpointing is free" is about a save that does not slow the work at all;
  the use made of it is fair.
- W8. Section 1 says the model stays in three places. It is also in: the target tests of issues, the resume brief,
  the reshaping of hot-file edits.

## What I tried to break and could not

- D1's ratio as arithmetic (by hand and on a grid: δ from 0.1 to 0.99, λ from 0.1 to 1, both forecast sides, sizes
  to 10 x*). It holds and is slightly tighter than claimed. The no-forecast figure 1 + b/(b + x/p) is right.
- The figures taken from 06 (0.59 against 0.584; about 35 % of the unflagged pairs), from the analysis (3 and 11
  helpers per check, as the waiting form), from w1-0405 (10N minutes), 120 pairs at 16 units, one copy from 10
  workers, the peak of the scalability law.
- The greedy bound for units of unequal length that cannot be interrupted: it holds [memory].
- Older-first as a way to avoid waiting in a circle: no cycle is possible, and in a finite job no unit waits for
  ever.
- Judging a landing against the failures at the base instead of a green suite: right for jobs that start failing. I
  could break details (F10, F11), not the idea.
- Own branch per unit, the stash refused: sound.
- A forecast as a filter with an exact check behind it: sound for text clashes; `git merge-tree` is exact for text
  at the moment it runs.
- Saving as often as it is free: follows from 10 in context.
- Every quote I opened is at the page cited and says what the notes say. The faults are in what is concluded.

## What I could not check

- Any size: clash rates of model units, δ, resume cost, flaky share, how often the stuck test would fire. Nothing
  has run.
- The kit's code at `8bc7d906` and the Mac run traces; how its sessions start and which hook events it uses (F13 is
  from knowledge of the harness).
- Sources 05 and 08, and most pages of 01 and 09: I relied on the notes' quotes there.
- Records not opened: a1-0337, a1-0338, a1-0345, a1-0346, a1-0406, a1-0407, v2-0426, w1-0402, w1-0404, x05-0303,
  x05-0336.
- Whether the file-prediction model works on a repository it was not trained on: the design says "built to
  transfer"; I found no measurement of that in what I opened.
- Everything marked [memory].
- The share of real jobs that gets no speed-up (F1 says how to count it).

## The smallest set of changes that would make it hold

1. Write it as one procedure (F3) and call the bounds what they are (F5, F9, F17).
2. Make the unit list follow the tests after every landing; accept a landing only if its target fails without it;
   pin the target tests (F2, F11).
3. Correct the three formulas: cZ/S' (F6), Q > j s (F8), the clash loss (F4).
4. Replace the stop rule with progress facts at save points, a cap with a formula, and a job-level stop (F7).
5. On a text clash, do not pause by default (F14); drop the overlap ranking until measured (F15).
6. Make landings recoverable (F10); give every constant a day-one value (F12); settle what a save point is (F13).
7. Before building: count the share of the owner's jobs the layer can speed up (F1), and put a token ceiling per job
   beside the time rule (F16).
