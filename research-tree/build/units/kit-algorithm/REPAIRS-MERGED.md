# The two round-two reviews merged: seven structural repairs for the designer (1 December 2026)

For the designer session of `docs/program/hypotheses/KIT-ALGORITHM-2026-12-01.md`. Merged from `REVIEW-FABLE-2.md`
(with its addendum) and `REVIEW-CODEX.md` in this folder, by the Fable session that wrote the first. Finding ids:
**Fa** = the Fable round-two report (D, B, C), **Cx** = the Codex round-two report (1 to 16). F1 to F19 and
"Codex 1 to 4" are round one, as in the document.

This is not a design and not a hypothesis. It says which structural decisions the findings come from, what a
repaired algorithm must have, where the ten readings already give it, and how each repair would be shown. The design
is the designer's work (CLAUDE.md rule 9); parts marked **[memory]** are from memory, not read.

## 0. The owner's words (verbatim; they outrank this file)

1 December, after both reviews: "I need you to keep in mind that our end goal is a algorithm that is generalized to a
certain extent, such that it becomes part of the harness kit. While it doesn't, my point is that it's not specific to
my workflow itself. We could reuse this harness kit elsewhere with other people as well. Some people else would be
able to use it as well, etc., etc. All of those cases understood. So it's not just about optimizations made for my
specific projects that would eventually end. It's about uh, creating an algorithm that works across code bases and
like stuff like that. Also, you can like merge both reviews into one ordered list of repairs for the designer, but we
have to consider the fact that it's not about fixing small issues and like it's like that thing where if something is
not being satisfied in a use case, we just create a lot of if statements such that when we encounter those problems
that we've discovered, they get catered, when in reality it's a structural algorithmic problem. It's a fundamental
issue in the process and algorithm itself. So that's my issue. The Your successor session or like parent session
actually had done research on this, hopefully, on algorithm analysis and parallel algorithms, all of that stuff. So
like learning research type stuff. So the goal is the algorithm design itself and integrating that into the kit,
because that seems to be our bottleneck. So we can replace the non-deterministic problems with the deterministic
output that we would be sure that it will perform according to expectations, etc., etc. Understood? Am I being clear
here?"

1 December, after seeing this list: "Okay, yeah, you can commit the review and the merge list. While additionally, I
was thinking that the limitations and ceilings we're hitting with this algorithm, would it be possible that some form
of AI, machine learning, deep learning, or whatever, graphs, graph transformers, like there's a lot of there's a lot
of stuff out there. Those things would help out. Those things would be actually good at these good where this
algorithm is not that good to make up for it. So we can have the perfect pipeline set up. What do you think about
that?" (Section 6 is the reviewer's answer.)

1 December, after the reviewer said a clash in meaning is caught by no algorithm and that a task's size is known only
when it ends: "To what extent would this pipeline algorithm stuff we're making would be good with, and if whether
you're saying that the model plus the algorithm plus the including the rules, etc., is better, or whether we don't
need the model at all. So, like, is the worst case being worked around here or not? Like, what's going on? This is a
kind of a weird thing. I'm a bit out. Also, you're seeing a clash in meaning. Isn't that compiler construction side
job, meaning clash, parsing, or stuff like that, or like graph rag algorithms, I, stuff like that. And task size is
only known once it ends. Still, I'm pretty sure like you're still underutilizing your ability and your the knowledge
that you have. So like, what are you getting at? Why are you not like getting to the point?" (Section 7 takes this up;
he is right on both counts.)

His earlier words are in `HANDOVER.md` section 1 and `REVIEW-HANDOFF.md` section 2.

## 1. The diagnosis

The two reviews hold about forty findings. They are not forty cases. The record shows what answering them one by one
does: section 5 of the document answered round one finding by finding, and round two found the same classes again.

| round one, and the document's verdict | found again in round two |
|---|---|
| F3, rules and not an algorithm, 22 open points: "answered" | Fa D4 (15 open points), Cx 5 and its audit of the 22 |
| F16, nothing bounds the tokens: "answered" | Fa B1, B2; Cx 3, 6 |
| F7, the stop rule: "partly" | Fa D3; Cx 3, 11 |
| F10, a landing final too early: "answered" | Cx 2 (a lost fix); Fa B7e |
| F5, F9, bounds for another machine: "answered" | Fa B4, B5; Cx 8, 10 |
| F11, inputs called facts: "partly" | Fa C4; Cx 14 |

Each reviewer also found handler faults the other missed (Codex the lost fix, Fable the healthy holder cut by the
budget). A third reader would find more. That is the mark of a structure that produces faults, not of forty slips.

The findings come from seven decisions in how the algorithm is built. In one sentence: the document is a scheduling
policy with theorems attached from other machines; what the kit needs is **a baseline that always makes progress,
with parallel work added as speculation that is paid from one enforced account and takes effect only at one commit
point**. Then the promises are true because the dispatcher enforces them, on any codebase, and not because a
borrowed theorem's assumptions happen to hold.

## 2. The seven repairs, in order

Each later repair leans on the earlier ones. For each: the structural fault, its symptoms in both reviews, why case
patches do not end it, what the repaired algorithm must have, where the readings give it, and when it counts as done.

### Repair 1. State the promise per class of codebase, in terms a program can enforce

- **Fault.** The guarantees are theorems about ideal machines: a fixed number of workers, releases from outside, a
  small fixed start cost, independent restarts. None is something the dispatcher enforces, and their constants come
  from one person's transcripts.
- **Symptoms.** Fa B2, B3, B4, B5, C1, C3; Cx 7, 8, 10, 13.
- **What it must have.** A contract in three parts.
  (a) Safety: what may reach the main line, for each strength of check a codebase offers (repair 5).
  (b) Cost: spend and time against a baseline the dispatcher can compute from its own records, not against a solo
  run nobody made.
  (c) Regime: a computed statement, from the start cost, the check's duration and capacity, the workers and the work
  seen so far, of when a split can gain. Outside it the kit runs as one session and says so. That is a deterministic
  output too.
- **Done when.** Every promise is either an invariant of the transition system (repair 6) or a measured quantity
  with its test (repair 7), and none rests on a constant from his transcripts.

### Repair 2. Bound the cost by one account the dispatcher enforces, with one session as the fall-back

- **Fault.** Five rules try to limit spending: two promotion credits, the rework guard, the restart budget,
  job-stop at two equal signatures, the halved window. Each has its own constant and its own borrowed theorem. None
  covers a retry. Nothing is conserved and nothing is shown to decrease, so there is neither a bound nor an end.
- **Symptoms.** Fa B1, B2, D3; Cx 3, 6, 7, 11.
- **Why patches fail.** A cap on redos, a corrected credit, a last term for the series and a stricter stop are four
  more rules. The next unpaid path (a plan call, a conflict session, a target run) needs a fifth.
- **What it must have.** One account per job.
  Credit comes only from item work that one session would also have done; work later discarded is charged back.
  Every cost that exists only because of parallel work is charged at its real amount, reserved before it starts: a
  session's start and reading, a redo, a restart, a discarded attempt, a plan call.
  A start the balance cannot pay does not happen; its items stay with the holder or go back to it.
  The holder never stops and takes back what a helper has not finished within its reservation.
  Then total spend is at most (1 + α) times the useful work plus one fixed allowance, on every job, for any spread
  of start costs, any rate of clashes, any codebase. It is true by enforcement, with no H1. And the job ends where
  one session would end, plus bounded waits, because the baseline is always running.
- **In the readings.** Heartbeat's own credit: only sequential transitions earn it, and τ is a charge on the fork
  (07 p4-6). Karger's amortised cost, "real plus potential" (03). The repair applies them to every overhead, not to
  promotions alone. α takes the place of k and is set by the regime of repair 1, not by the minimax of section 3
  (Fa B5, Cx 10).
- **Done when.** Replays of the cost counterexamples (start-up earning the next start-up: Fa B1, Cx 6; the retry
  loop: Fa D3a, Cx 3; the item that cannot be done: Fa D3b; the cutoff reached too late: Cx 11) end inside the bound
  with the job finished by the holder.

### Repair 3. One commit point: results computed ahead are observations; only the head decides

- **Fault.** A result on an unpublished tree changes lasting state: it closes a unit, strikes a test from K, starts
  model redo, fixes a verdict. I2 applied the commit rule to what sessions read and not to what the dispatcher
  itself writes.
- **Symptoms.** Fa D2a to D2c, addendum 1; Cx 2 (all five histories), 4 (I4), 8.
- **Why patches fail.** Each history got its own guard, and the sixth was found by one reviewer and missed by the
  other.
- **What it must have.** Per-test observations stored under the exact tree, environment, check specification,
  attempt and queue generation. Lasting changes (publish, close a duplicate, change K, authorise redo, report) only
  when an item is the head, judged against the published line and the current K. Everything else is a cache that can
  be thrown away without effect. "Testing ahead gives the verdicts of testing one at a time" then becomes a property
  to check, not a sentence to argue.
- **In the readings.** BHG: recoverable, cascadeless, output deferred until commit (08 p7-11). Zuul keeps a failing
  change behind a failing one unjudged (09, "Testing in parallel"). Validation at commit in optimistic concurrency
  control [memory].
- **Done when.** For every queue up to a chosen length, with every mix of pass, fail, duplicate and conflict, the
  checker of repair 6 shows the same published trees and the same K as one-at-a-time testing.

### Repair 4. Separate the three things a "unit" fuses: the task graph, a session's batch, a landing

- **Fault.** A unit is at once the job being scheduled, the amount one session carries, and the thing validated
  and published. So the split rule, sized to pay for a start, also fixes how late a fault is found, how much is
  redone and which dependencies can be met.
- **Symptoms.** Fa D5, D1c, D4 (what a redo keeps, "the later half"), B6; Cx 1 (the deadlock, eligibility of a half,
  the claim race), 9.
- **What it must have.**
  (a) Items with precedence are the jobs of the scheduling model; that is what Sgall's and Graham's theorems are
  about (04, 05).
  (b) A batch is the items one session holds, chosen to pay for its start. Granularity control belongs here and
  only here.
  (c) A landing is the smallest run of a session's commits that is valid alone, queued as soon as it exists.
  Precedence is then met by an item's publication, a failure names an item, a redo is one item, and a claim is per
  item and atomic. The price is more check runs, which is why the check's cost model is part of the design (repair 5).
- **Outside the readings.** Batching with set-up times, and tasks whose speed-up carries an overhead, in scheduling
  theory. Not among the ten sources (the unread pages of 06 may hold the set-up part). To be put to the owner before
  any reading.
- **Done when.** Cx 1's two-item example and Fa D5a to D5c run without deadlock, each fault found at its item.

### Repair 5. Make the check a parameter of the model, with its strength declared

- **Fault.** The check is assumed to be a full run per landing with stable per-test ids, deterministic, of one
  duration, in contexts that do not slow each other. On another codebase each assumption fails in its own way. On
  this one its duration alone holds the best-case gain to 1.2 times (Fa C3).
- **Symptoms.** Fa D1, B7, C2, C4, C5; Cx 4, 7, 12, 14.
- **Why patches fail.** "No targets", "flaky", "a renamed test", "a red base", "no test command" handled one by
  one are the pile of ifs. They are one missing object.
- **What it must have.** A check interface with levels (none; a command that passes or fails; per-test results;
  per-test results with pinned specifications) and, for each, what the kit promises and whether it splits at all.
  Obligations as observations with their evidence, three-valued (passed, failed, unknown), never a bare id. The
  check's service (duration, how many at once, batching or selection) as measured parameters that feed repair 1's
  regime: what the gate can carry in an hour sets the batch and landing sizes of repair 4 (Cx 12: at 341 s a unit and
  596 s a run, one worker already over-feeds one slot).
- **In the record.** The library's ranking, a hypothesis: shorten the run, batch what waits, test ahead (c1-0403 to
  c1-0405). The document took the third alone.
- **Done when.** One transition system runs with the level as a parameter and no handler names a special case of
  emptiness or flakiness.

### Repair 6. Write the dispatcher as a total transition system and check it exhaustively before proving anything

- **Fault.** Handlers in prose over a state that is partly implied, with lemmas by reading.
- **Symptoms.** Fa D1a, D3e, D3f, D4; Cx 5, 16; F3's 22 points.
- **What it must have.** State spelled out per object (job, item, attempt, queue entry, obligation) with ids and
  generations. Every state and event pair defined. Idempotent actions. Events for the end of the base run, a ready
  plan, a change of head, a failed attempt, an acknowledged cancel, the close. I1 to I4, the account's bound and the
  serial equivalence of repair 3 as predicates. An exhaustive check on small instances, which section 2.2 already
  says is possible and which the tree build did (r57-0167). Replay from one ordered event log.
- **Why this is the step that makes it an algorithm.** It answers his "a set of rules isnt really a algo???": the
  object is a machine whose every move is defined and whose properties are checked, and the Rust build can be tested
  against the same table.
- **Done when.** The checker finds no violation up to the chosen size and every counterexample history of both
  reviews is among its cases.

### Repair 7. Constants are priors measured in the job at hand; generality is shown on held-out repositories

- **Fault.** The start cost, the unit length, the restart unit and the shares of who is served come from one
  person's transcripts on one PC, and medians stand where bounds are needed.
- **Symptoms.** Fa B1 (the median), C1, C4, C5; Cx 12, 13, 14.
- **What it must have.** With repair 2 charging real amounts, a wrong prior changes the speed and never the bound.
  Each parameter gets a cautious start, an estimate from the job itself and a logged replacement. The count of his
  jobs chooses what to evaluate and nothing else. The evaluation is Cx 13's: one session, the present kit and the new
  dispatcher on the same snapshots, requests and acceptance, whole repositories held out, jobs that should not split
  included. It needs the owner's word and a cap before any run (rule 3).
- **Done when.** The promises of repair 1 are reported per class of codebase on repositories the design never saw.

## 3. The ceiling no dispatch rule moves

In the best case at the document's constants a 40-minute job gains 1.2 times with a ten-minute check, and the first
helper starts 214 s plus one check run after the job (Fa C3). Two parameters set this, and both are structural.

- **The start cost.** Heartbeat's promoted branch inherits its environment at no cost (07 p6, the rule HBPromote).
  A fresh session reads it again: 210 s of a median 341 s. The theorem's regime is a start cost far below the work
  between promotions. A helper that begins from the holder's context instead of from nothing would move the kit
  toward that regime. Untested; to be measured before a design assumes it.
- **The check.** Repair 5.

## 4. What to keep

- The serial-gate bound as a reference scheduler: both reviews re-derived it for a fixed machine, and Codex
  enumerated 12,288 small schedules without a violation (Cx 8, Fa B4).
- Sessions read only published trees (Fa "What held", Cx "What held").
- The event-driven shape and the split between what a model decides and what the program decides (section 2.4).
- Testing ahead on a long suite: 1.2 to 1.8 times over one check at a time in the ideal replay (Fa C7).
- Splitting without a forecast, by credit earned: the idea of repair 2 is heartbeat's, applied to every cost.

## 5. What "general" asks of the algorithm

- No constant from one person's history in any promise (repairs 2 and 7).
- A defined behaviour and a stated promise for every strength of check, the codebase with no tests included
  (repair 5).
- Nothing that assumes this PC: threads, memory, one token plan's windows (Fa B3, Cx 8).
- Parts written by a model (a plan, acceptance tests, declared order) treated as proposals that pass a program's
  admission tests or are refused, with one session as the result of a refusal (Fa C4, Cx 14).
- An evaluation on repositories and people the design was not made on (repair 7).

## 6. Where trained models could fit (the owner's idea of 1 December; the reviewer's reading, not a design)

**The division of work.** The algorithm is strong where nothing may go wrong: what lands, and how much is spent. It
is weak where it lacks knowledge, because it is built to decide blind: it does not know which files an item needs,
which items clash, which failures share a cause, or how large an item is. Those are guesses, and guessing from
examples is what a trained model does. So a model gives advice in those places and the algorithm keeps the decisions
that must hold. With repairs 2 and 3 in place a wrong guess costs speed and never safety or the spending bound,
which is his "the wrong guesses should be cheap" of 1 December. Round one's design had this form (algorithms with
predictions; Cx 15); this round removed every forecast, the useful ones with the harmful.

| place in the algorithm | what it lacks | what a model would supply | in the record | a wrong guess costs |
|---|---|---|---|---|
| a helper's start (210 s and 1.26 M tokens before its first write) | which files to read | the files for the item's text | the "which files" model: issue, error or change text to ranked files of any repository (`docs/program/hypotheses/one-model/`), a hypothesis, nothing built | the helper searches as it does today |
| which items run side by side | a clash is known only when a unit ends (Fa D5b) | the predicted files of each item; items that overlap share a batch or land in order | the same model, its issue and change questions | a clash found at the commit point, as today |
| one cause, many failing tests (Fa C7) | which failures belong together | the files each error points to | the same model's error question; the hypothesis says it has no labelled data yet | the duplicate fix of today |
| the order of tests in a check | which tests a change touches | an order that fails sooner | not in the record | nothing: the full run still decides |
| the size of a batch (repair 4) | how large an item is | an estimate of its work | not in the record | a batch too small or too large, inside the account |

**What stays out of any model.** What lands, K, the account, the commit rule. Skipping a test is a matter of proof
(a dependency graph), not of a guess.

**What it does to the ceiling of section 3.** It can lower the start cost (the first row) and the rework (the second
and third). It does not shorten the check; repair 5 does.

**Conditions.** The kit must hold its promises with no model present, and gain when one is. A model enters only after
it is shown on repositories it was not trained on, judged by what it changes in the seven measures and not by its own
score. It runs on the card or the processor, so it spends no tokens at use. At use a trained model is a fixed
function, the same answer for the same input: it is not the run-time decision by a language model he ruled out on
30 November, but it can be wrong, which is why it advises and does not decide.

**Not judged here.** Which form of model (the record's latest hypothesis replaced its graph network by a fixed
expansion and two trained text models). `docs/program/learning/` was not read for this section, so nothing here
judges a model's design (rule 9).

## 7. The layer the design lacks: facts read from the code (the owner's point of 1 December)

**The point.** The scheduling rule is not where the gain is; it has to be small and safe. The gain is in knowledge
about the code, and most of that knowledge is a fact a program can read by parsing the repository, with no trained
model. The document decides blind by choice (it removed round one's forecasts), and that choice produces the worst
cases both reviews list. Three layers, each for one kind of question:

1. **Guard rules** (repairs 2, 3, 6): whatever the other layers get wrong costs speed only.
2. **Facts from the code's structure** (compiler-style analysis and a code graph: definitions, references, calls,
   imports, which tests reach which code). Exact, repeatable, the same on any codebase that can be parsed. Where a
   language has no such tooling the kit still runs, on layer 1 alone.
3. **A trained model** (section 6), only for what the code cannot tell: from plain words to a place in the code.

**What layer 2 supplies, and to which repair.**

| what the algorithm lacks | the fact | feeds |
|---|---|---|
| which items can run side by side | their code neighbourhoods do not meet | repair 4, the batches |
| a clash in meaning between two changes | one change alters a symbol the other reads or calls: that pair is checked again or re-read. This is the read-set check git's merge does not make (Fa C6, Cx 4 on I2) | repair 3, at the commit point |
| which tests a change can affect | the tests that reach the changed code | repair 5, a shorter check |
| how large an item is | how much code it touches; the job's own earlier items | repair 2, the size of a bet |
| what a helper must read first | the part of the graph around its item | section 3, the start cost |

**Two statements of the reviewer corrected.**
- "A clash in meaning that no test sees is caught by no algorithm" was too strong. It is a program-analysis problem
  with tools. In the library: a verifier judged merges for meaning in about half a second each and found textual
  merges that were wrong (w1-0347; Java, one method at a time, a filtered set of 52); generated tests found 9 of 28
  known clashes in meaning (w1-0348, a preprint). Against over-trust, measured here: a lint and strict type check
  caught 0 of 10 located defects in the clinic (t7-0105; one form, one repository). So analysis narrows the gap most
  when it asks "which changes touch connected code" and sends that pair to a check; it does not prove a merge right.
- "No scheduler can promise better than about twice the best schedule" holds for a scheduler that knows nothing.
  With sizes known and items independent the bound of longest-first is 4/3 - 1/(3n) (r57-0309). Rough sizes lie
  between [memory]. Blindness is a choice of this design, not a fact of the problem.

**Not in the library.** Interference from a call graph or from symbol-level read and write sets ("static analysis",
"call graph": not recorded). That part is from the reviewer's memory. Teaching material on program analysis and
compiler front ends would have to be read before a design rests on it, and reading needs the owner's word (rule 3).

## 8. What the speed-up figure is, and what raises it (the owner's question of 1 December)

His words: "Okay, so given that we have completed this pipeline, made it, all of that is set and done, the expected
speed up being 1.2 to 1.7 times is very low speed up considering the amount of work and systems we're building.
Understood? So the speed up is a bit disappointing. How are we going to handle that? How are we going to cater that?
Because are you talking speed up in terms of the specific pipeline itself, or like the overall speed up of installing
the harness kit compared with the normal serial progression or the dynamic workflows of Claude Code itself, like
stock work?"

**What 1.2 to 1.7 is.** The best case of the document's blind split rule alone, against one session working in
sequence, for a 40-minute job, with a 596-second check (1.2) or a 120-second check (1.7). A calculation (Fa C3), not
a measurement, and not the kit against stock Claude Code. No comparison of the kit with stock exists.

**Why it is low.** The rule splits only after the holder has worked 214 s plus one check run (810 s at this
repository's suite) and then gives away half. On a 40-minute job most of the work is over before the helpers exist.
That wait is the price of deciding blind. It is not owed when the parts are known at the start (a list of issues or
failing tests) or when layer 2 shows them separate.

**The time of a job whose parts are known and separate:** helper start + work / workers + one check. Best case, no
redo; each row is against one session that does the same work and runs the same check [script, 1 December].

| 40 minutes of work | time | speed-up |
|---|---|---|
| the blind rule as designed, check 596 s | 2,402 s | 1.25 |
| split at once into 8, start 214 s, check 596 s | 1,110 s | 2.7 |
| the same with a 120-second check | 634 s | 4.0 |
| the same with a 60-second check (only the tests a change reaches) | 574 s | 4.3 |
| the same with a 30-second start (the helper handed its code) | 390 s | 6.3 |
| the same with 16 workers | 240 s | 10.3 |

For four hours of work the first row of splitting at once is already 5.7 and the last 14.6. The 30-second start and
the 60-second check are targets, not measurements. Redo lowers every row; token windows cap the workers; each helper
costs its start in tokens.

**What follows for the design.**
1. Split by knowledge first, at once and to the width the check and the windows allow; keep the blind rule as the
   fall-back for work whose shape is unknown.
2. The check and the start are the two terms that do not shrink with workers. They set the floor (3.7 times with
   endless workers at 214 s and 596 s; 27 times at 30 s and 60 s). Layer 2 is what lowers both.
3. The baseline that decides whether the kit is worth installing is stock Claude Code, not one session. In his large
   jobs the model already kept 2.2 threads busy by hand (work over wall time; section 4 of the document), and its
   usual test command takes about one second, not a full suite (`constants.json`). A kit at 1.2 to 1.7 against one
   session adds no speed over that. The three-arm comparison (one session, stock, the kit) on the same tasks has not
   been run; it needs the owner's word and a cap.

## 9. Limits of this file

The seven repairs are the reviewers' reading of two reviews. They name requirements and existing mechanisms; they do
not choose forms or constants. Nothing here was run on the kit. The points marked [memory] and the two topics named
as outside the readings need the designer's own reading, and a written hypothesis with its alternatives goes to the
owner before any build.
