# Rounds, tries and what is handed back, solved from fault tolerance: a reasoned hypothesis (11 December 2026)

> **Read with `research-tree/build/KIT-CURRENT-FACTS.md` (note added 11 December 2026).** The figures in this file were worked out before the teammate's raw logs were measured, and were not computed again. Measured since on kit v3: the second model's look takes 5.7 s at the median and 7.6 s at the mean, not the fitted 33 s; a wave's own time is 84 s, not 29 s; each failed round failed on one place left without an accepted change, whose old text no longer built against the plan; accepted places always fitted (0 misfits in 1,005). This design's premise, a round failing on a place left, is what the logs show; its figures were still worked out on the old inputs. Where this file and that one differ, that one is the later.

Written by session f3236a74 (field session F3, kind analyse, Fable) on the brief
`research-tree/build/briefs/KIT-BOTTLENECK-FIELDS-2026-12-11.md`. The owner's words in its section 1 outrank this
file.

**Standing. A design on paper and figures computed by a formula. No model was called, no pipeline built, no
codebase run, and he has not passed it.** Marks: [m] measured (the teammate's report and the audit), [c] computed by
a program, [fit] fitted by the formula's session, [assumed], [mine] this session's reasoning. A formula's figure is
an estimate, not a test.

Not reached by a graph of thoughts: one session read the teaching material itself, wrote the mechanisms, derived the decisions in the order of section 4 and computed the gain with one program on the repaired formula; no separate thoughts were generated or scored.

The learning notes behind every decision: `docs/program/learning/MECHANISMS-FAULT-TOLERANCE.md` ("the notes", with
entry numbers). The program: `kit-sandbox/scripts/v2/formula/fields/F3/f3-rounds.mjs`; its output:
`kit-sandbox/runs2/formula/fields/F3/f3-rounds.md`.

## 1. The bottleneck, and the classical problems it is

In the pipeline a round fails when one place is left unaccepted; the next round starts with a new plan request, a
search through a failed whole check, and places written again. A failed place gets more tries and, as built, writers
on other models. A place that fails every try kept a stand-in body that crashed, and the kit hands back nothing
while one is left.

Sizes. Share of place-runs left: 0.33 % (0.11 to 0.76 %) [fit]. A second round is 64 to 66 % likely at 350 places,
91 to 93 % at 1,000 and certain at 3,000 [c]. The extra rounds are 19 to 35 % of the kit's time at 350 places, 18 to
37 % at 1,000 and 15 to 34 % at 3,000 [c, the formula's expected values]. Three models' first tries failed together
on 33 of 92 places, 6.5 expected if independent; Opus passed no place Sonnet failed [m]. 3 of 8 runs handed nothing
back, all three through the stand-ins [m, the audit's B1].

Three classical problems, each with its law in the notes:

1. **A whole that needs every part** (notes 2.1 to 2.3, 2.5). All n places pass with chance (1 - phi)^n. Making
   each part better cannot beat the count; the redundancy has to sit at the part.
2. **Recovery after a detected error** (notes 5.1 to 5.4): backward (throw away, run again) or forward (finish from
   where things stand), and how far back.
3. **Redundancy by versions written apart** (notes 4.1 to 4.5): versions fail together where the difficulty lies in
   the input, not in the writer.

## 2. The answer in short

1. **A place that runs out of like tries no longer fails the round.** It goes at once, inside the round, to a last
   alternate of another kind: one session with tools, working on the copy that holds everything accepted so far,
   judged by the same checks. The round fails only for what no writer can repair: a fault in the plan itself.
2. **Second writers on other models are not a rung of the ladder.** They fail where the first failed. The order of
   alternates is by cost over the chance of passing given what has already failed; by the build's own table the
   session comes before a stronger model on the same view.
3. **A check never charges a place for its neighbour's stand-in, and no stand-in can land.** Landing stays all or
   nothing behind the whole check. If the last alternate fails too, the job goes to one session with the accepted
   work; a partial result is handed back only where the person set that before the job, and is named as partial.
4. **The gain by the formula** (estimates). With one in four of the places left still unresolved (g = 0.25,
   assumed): at 3,000 places the baseline cells 0.24, 0.58, 1.33, 0.81 (16 lanes, 4 slots) become 0.26, 0.62, 1.48,
   0.87, and 0.54, 1.35, 2.49, 2.00 (50 lanes, 16 slots) become 0.61, 1.53, 2.84, 2.27. A job that takes the plain
   session one hour gains 4 to 14 minutes, one that takes six hours 19 to 62 minutes (50 lanes, 16 slots). The floor
   (every place left resolved in place) is 0.79, 1.95, 3.65, 2.80 and 39 to 138 minutes on the six-hour job.
5. **Not known:** g. It is the share of the places left that the last alternate cannot finish. Nothing measured
   fixes it; one measurement without the pipeline does (section 9).

## 3. The pipeline's rule, stage by stage

For each place, in the round it belongs to:

1. **First try**: one request, as now. Checks of form, then the slot (build or type check, the reaching tests),
   then the look where the count asks.
2. **A failure is classed by a program before anything is tried again** (D204): the carrier's (no try used); form
   (one more request told what was found); rightness, worker-side (step 3); request-side, failing alike on an entry
   (step 6); a neighbour's stand-in or an unaccepted neighbour in the check's path (void, no try used, the place
   waits for that neighbour; D209).
3. **One remake**, a fresh request told the verdict, with the view widened once if a need was raised. [The unit
   stage: this took the landed share of told places from 58 to 72 of 92, m.]
4. **The last alternate, at once** (D207): a session with tools on a copy holding every accepted place, given the
   place, its entries and the verdicts so far. Its write set is the place; whatever it writes outside is cut off
   and becomes a need. Its result passes the same row of checks and looks. It starts the moment step 3 fails, takes
   a lane ahead of fresh places, and the round does not close before it ends.
5. **A stronger model on the same view** is tried before step 4 only for a kind of place whose stored joint table
   gives it a lower cost over conditional pass share than the session (D206). Start: not tried.
6. **Request-side faults** go to the head as an amendment of the entries they contest, when the round closes. Only
   then is there a later round: the places a changed text was given to run again (D208).
7. **If step 4 fails**: the place is held with its cause. The round closes, no whole check is run on a result known
   to be incomplete, and the job leaves the width: one session receives the accepted copy and the open places
   (D211).

## 4. The graph of decisions, and the decisions

D204 (the fault model) decides D205 (where the redundancy sits), D206 (the order of alternates), D209 (stand-ins and
blame) and D210 (one cause, many failures). D205 and D206 decide D207 (the last alternate). D207 decides D208 (what
a later round is) and D211 (what is handed back). D205 to D211 decide D212 (the gain through the formula). D212
decides D213 (what must be measured). The numbers continue the kit's own.

### D204. A place's failure is classed before it is tried again: the class decides the response

**Depends on.** The final design's part 9 (classes told by a program); notes 1.1 to 1.4; the audit's B1 and B3.

**Alternatives.** (a) Every failure is a try used, and the response is another try (the build: up to four, then a
stand-in). (b) Classes by the party at fault and by whether the fault can pass on a like try: the carrier's;
form; worker-side rightness; request-side; a neighbour's. (c) Leave classing to a model.

**Ruled out.** (a): a fault that persists produces its error however often one tries again (notes 1.4); on e1 one
place failed 12 of 12 tries over three rounds on a neighbour's crashing stand-in [m]. (c): the classes are facts a
program holds (which text the check ran, the hash of its message, whose body the trace names); a model's statement
about them is a second thing that can fail.

**Choice.** (b), as the final design has it, with one class added: a check whose path holds an unaccepted
neighbour's body or a stand-in is void, uses no try, and is charged to that neighbour.

**Why.** The same symptom has different owners (notes 1.1): a failing check may be the place's fault or the fault
of a part it depends on. A try again is redundancy in time and masks transient faults only; persistent ones need
redundancy of another kind or a report upward (notes 1.4, 3.1). Blame decides what gets repaired (notes 1.2, the
counterexample).

**Rests on.** record: `docs/program/learning/MECHANISMS-FAULT-TOLERANCE.md` ;
record: `harness-kit-final/ARCHITECTURE.md` ; record: `research-tree/build/units/kit-v3-audit/AUDIT.md`

**Refuted if.** In the run logs most failures of a place cannot be put in a class by a program from the check's own
output; or places classed worker-side pass on a like try as often as on an unlike one.

### D205. The redundancy sits at the place, not at the round

**Depends on.** D204; the formula's D177 (a round fails with chance 1 - (1 - phi)^n); notes 2.1 to 2.5.

**Alternatives.** (a) Lower phi by better first tries and stop there. (b) Keep the round as the unit that fails and
make later rounds cheap (the final design: only the places a need touches run again). (c) Recover each failed
place in place, inside the round, by an alternate; the round is not failed by a place that is still being
recovered.

**Ruled out.** (a) alone: however small phi is, there is a size beyond which the whole fails (notes 2.1); at the
fitted 0.33 % a round of 1,000 places passes 3.7 % of the time [c]. (b) alone: it leaves the series law in force
and pays, for each failure, a plan request, a failed whole check and a new round; the extra rounds are 15 to 37 % of
the kit's time at 350 to 3,000 places [c].

**Choice.** (c), with (b) kept for what (c) cannot repair.

**Why.** One more try at each failed part against one more run of the whole: at 0.33 % and 1,000 parts 98.9 %
against 7.2 %, and about n phi part-works against n (notes 2.3, on independent tries; D206 and D207 say what stands
in for independence). The modules must be the unit of failure and of replacement for a small redundancy to be
enough (notes 2.2). An action with one saved state at its start has an expected time that grows exponentially with
its length; with a saved state after each checked sub-module it grows in proportion (notes 2.5): accepted places
are those saved states, and the build already keeps them (the audit, "Not a fault").

**Rests on.** record: `docs/program/learning/MECHANISMS-FAULT-TOLERANCE.md` ;
record: `docs/program/hypotheses/KIT-SPEEDUP-FORMULA-HYPOTHESIS-2026-12-11.md` ;
record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/fields/F3/f3-rounds.md`

**Refuted if.** With recovery in place, the share of rounds that fail does not fall below the series law at the
measured phi; or the places left come in clusters with one cause, so that recovering them one by one costs more
than a new round (D210 is the guard).

### D206. The order of alternates: by cost over the chance of passing, given what has already failed

**Depends on.** D204; her joint table of three models on 92 places; her unit stage; notes 3.2, 4.1 to 4.5.

**Alternatives.** (a) Several writers on every place from the first try, the best kept (the build: N versions).
(b) Like tries until a cap. (c) A recovery block: one primary, the checks as its acceptance test, alternates only
on failure, in a fixed order by strength of model. (d) The same block, the order computed: lowest cost over
conditional pass share first, from the joint table kept per kind of place.

**Ruled out.** (a): every version on every place pays the lanes and the slots twice (writes 2.07 a place-run as
built [m]) and needs no voter here, since a test made for the place exists (notes 4.2); her table: Opus passed no
place Sonnet failed, all three passed 59 where Sonnet alone passed 58 [m]. (b): like tries on a persistent fault
(notes 1.4). (c): strength is not difference; versions fail together where the input is hard (notes 4.3, 4.4).

**Choice.** (d). Start order: the first request; one remake told the verdict (and one widening on a need); the
last alternate of D207. A stronger model on the same view enters only where its ratio is the lower one.

**Why.** The exchange argument (notes 3.2): i goes before j exactly when c_i / p_i is not above c_j / p_j, with p
taken given the earlier failures. A stronger model's try costs about 55 s (a write, a check, a look [m, fit]) and
passed 0 of 34 places the first model failed: at most 8.4 % at 95 % [c, from m], so at least 650 s a success. The
last alternate costs about 235 s [assumed, D207] and passes with 1 - g: 310 s a success at g = 0.25, below 650 s
for any g under 0.64 [c]. What moves the hard places is a change in what the writer is shown or may do (notes 4.5):
the remake told the verdict and the widening recovered 14 of 34 failed places; the short session, which could read
and run, 22 of 34 [m, the unit stage, graded by the real commit's tests].

**Rests on.** record: `docs/program/learning/MECHANISMS-FAULT-TOLERANCE.md` ;
record: `research-tree/build/KIT-RESULTS-2026-12-10.md` ;
record: `research-tree/build/units/kit-v3-audit/AUDIT.md` ;
assumption: the joint table of one codebase and one kind of grading carries to places inside the pipeline; the
order is recomputed per kind once the store holds 20 cases.

**Refuted if.** On a second codebase a stronger model on the same view passes more than a fifth of the places the
first model failed twice; or the remake told the verdict passes no more often than a like try.

### D207. The last alternate: one session on the accepted copy, started at once, judged by the same checks

**Depends on.** D205; D206; the final design's lanes 2 and 6 and part 12; notes 4.1, 5.1, 5.4, 7.2.

**Alternatives.** (a) None: the place is refused and the round fails (the design). (b) More single requests with
ever wider views. (c) A session with tools on a copy holding all accepted places, its write set the place, its
result a proposal through the same row. (d) The same, started only when the round closes. (e) A person.

**Ruled out.** (a): D205. (b): the first widening took needs from 15 % to 4 % of places and the rest stayed [m];
a request cannot run the test and read what it finds. (d): the round's writing would wait for it at its end by its
whole length; started at the place's last failure it overlaps the round (D212: a mean 50 to 100 s added at 50
lanes, 20 to 40 s at 16 [c]). (e): the last resort of D211, not a rung.

**Choice.** (c). It is the same mechanism as the design's lane for an island too large for one request and for a
job that leaves the width; it differs only in when it starts.

**Why.** An alternate must differ where the difficulty lies (notes 4.3, 4.5). The plain session is the one writer
measured to finish every job the kit left open: 8 of 8 handed back, among them the jobs holding the 13 places the
kit left [m]; that bounds its failure share on such places at 21 % with 95 % [c, 0 of 13], with the caution that
the session did those places in its own design, not as a repair in the kit's. Forward recovery needs to know what
remains and the means to do it (notes 5.1): the ledger and the copy give both. A step that fails for a fault in
itself is stuck unless it has an alternate (notes 5.4, the counterexample). A path used only in trouble is the one
most likely to be broken (notes 7.2): this one is the lane the design uses daily for islands. Every use is counted
and reported per job (notes 7.1); a share above 0.76 % of places, the top of phi's interval, raises the alarm that
something upstream has changed.

**Rests on.** record: `docs/program/learning/MECHANISMS-FAULT-TOLERANCE.md` ;
record: `harness-kit-final/ARCHITECTURE.md` ; record: `research-tree/build/KIT-RESULTS-2026-12-10.md` ;
assumption: its time is the session's start (150 s, drawn 120 to 195) plus 40 s (the largest seconds a place
measured for a plain session) plus three checks; its unresolved share g is 0.25, between the floor and the 0.6 of
the unit stage's weaker session (12 of 20 left).

**Refuted if.** On places one request and one remake leave, a full session resolves fewer than four in ten; or its
results fail the whole check more often than single requests' do; or it takes more than about 20 minutes a place,
at which the tail it adds outweighs a round at 1,000 places.

### D208. What a later round is: an amendment of the plan, sized to what it touches

**Depends on.** D207; the audit's B2; the final design's part 11; notes 5.2, 5.3.

**Alternatives.** (a) The whole plan written again and every place it touches run again (the build). (b) The head
amends entries; a walk lists the places given a changed text; the plan request is made as for the whole job (the
formula's reading: 17 places a place left, the plan request at the size of the job). (c) As (b), and the
amendment request holds only the contested entries and the places that bear on them.

**Ruled out.** (a): one place left on f1 had 329 of 348 places written again [m]. (b)'s plan request: at 1,000
places a request sized to the job is about 760 s [fit] for an amendment that touches some 17 to 60 places.

**Choice.** (c). A later round exists only for a request-side fault. The share that runs again is by lineage:
every place whose request was given a text that changed, cut where a remade place's outward text is unchanged.

**Why.** Run again only what failed, keep what is already accepted (notes 5.2). How far a change reaches is set by
the shape of the dependence: an entry read by few places is a narrow dependence, an entry every place reads a wide
one that forces a full run (notes 5.3). So the head's amendment is held to the contested entries, and an entry
that bears on every place is the costly case the plan should report before the round. The size of the plan request
is field F4's term; it is computed apart here and left to the joining session.

**Rests on.** record: `docs/program/learning/MECHANISMS-FAULT-TOLERANCE.md` ;
record: `research-tree/build/units/kit-v3-audit/AUDIT.md` ; record: `harness-kit-final/ARCHITECTURE.md` ;
assumption: an amendment request's time follows the fitted law of plan requests at the number of places that run
again; r = 17 rests on one round of one job.

**Refuted if.** Amendments of single entries regularly change the outward text of more than a tenth of a job's
places; or an amendment request takes as long as the first plan request.

### D209. Stand-ins and blame: a check reads accepted or base text only; a stand-in's failure is never the place's

**Depends on.** D204; the audit's B1; the positions design (which place waits on which); notes 1.2, 1.3, 5.4.

**Alternatives.** (a) Crashing stand-ins in each round's copy, any failure charged to the place under check (the
build). (b) The old text kept wherever it builds, stand-ins elsewhere, failures still charged to the place.
(c) A place's check runs only against base text, accepted text and the plan's stubs for building; a place whose
reaching tests run a body another place of this job writes is ordered after it; a stub that is reached marks the
result void and names its own place; nothing holding a stub can land.

**Ruled out.** (a): all three runs that handed nothing back [m]. (b): it removes most stand-ins and keeps the
wrong blame for the rest.

**Choice.** (c).

**Why.** Detection and containment belong where the error arises, at the smallest part that holds it (notes 1.3).
A stand-in that stops loudly is a sound fail-fast part; the fault of the build was the missing boundary: the
caller could not tell the neighbour's stop from its own failure (notes 1.2). Reading only committed work is the
rule that prevents cascading roll-backs between steps run side by side (notes 5.4). The refusal to land a stub is
kept: it is what made the hand-backs clean.

**Rests on.** record: `docs/program/learning/MECHANISMS-FAULT-TOLERANCE.md` ;
record: `research-tree/build/units/kit-v3-audit/AUDIT.md` ;
record: `docs/program/hypotheses/KIT-POSITIONS-HYPOTHESIS-2026-12-10.md`

**Refuted if.** With the rule built, a place still uses tries on failures whose trace lies in another place's
unaccepted text; or the ordering it adds lengthens the chain by more than the rounds it saves.

### D210. One cause, many failures: the entry is stopped, not its places retried

**Depends on.** D204; the final design's "first results" rule; notes 6.1, 6.2.

**Alternatives.** (a) Treat every place alone. (b) The design's rule: the first starts hold one place of every
entry and kind; when two of the first three answers on an entry fail alike, its other places are held and the
entry goes to the head. (c) Fire all places and sort the failures at the round's end.

**Ruled out.** (a) and (c): under a special cause every part made after the change is bad until the cause is
repaired, and the delay to detection is paid in bad parts (notes 6.1, 6.2); here in tries, slots and uses of the
last alternate, which is priced for single places.

**Choice.** (b), unchanged, and stated as the guard of D205 and D207: places failing alike on one entry are
request-side and never reach the last alternate.

**Why.** The series law assumes places fail apart (notes 2.1); where they share a cause, fewer rounds fail and
each failure is larger, and the remedy is the cause.

**Rests on.** record: `docs/program/learning/MECHANISMS-FAULT-TOLERANCE.md` ;
record: `harness-kit-final/ARCHITECTURE.md`

**Refuted if.** Failures on one entry are not alike by the hash of the check's name and message although one
amendment repairs them all.

### D211. What is handed back: all or nothing behind the whole check; one session before nothing; a part only by setting

**Depends on.** D207; D209; the final design's three limits and lane 6; notes 1.2, 5.4, 5.5.

**Alternatives.** (a) Nothing unless every place is accepted within three rounds (the build: 5 of 8). (b) Rounds
without end (the formula's design). (c) The result with a stand-in for what is missing. (d) Landing stays one
atomic step behind the whole check on exactly the result landed. When the last alternate fails, the job leaves the
width at once: one session gets the accepted copy and the open places and finishes the job as a plain session
would. Only if that fails too, and only where the person chose it before the job, the largest part that is closed
under dependence and passes the whole check is handed back, named as partial with the open places listed.

**Ruled out.** (a): it throws away accepted work a session could complete. (b): no bound. (c): the one measured
strength, nothing faulty handed back, rests on never landing a stand-in.

**Choice.** (d).

**Why.** An action that cannot be undone waits until every check is complete (notes 5.5); the landing is that
action and stays whole. A long job cut into committed steps can go forward from where it stands or be stuck; the
remedies are an alternate or a person, and running it as one atomic action loses everything and still needs the
repair (notes 5.4). Fail-soft is a stated smaller service, chosen in advance (notes 1.2): a partial result is one
only if the person set it and the report says what is missing.

**Rests on.** record: `docs/program/learning/MECHANISMS-FAULT-TOLERANCE.md` ;
record: `harness-kit-final/ARCHITECTURE.md` ; record: `research-tree/build/units/formula-paper/REPAIR.md`

**Refuted if.** Jobs that leave the width for one session are handed back less often than plain sessions hand back
the same jobs; or partial results are taken for whole ones by the people who receive them.

### D212. The gain through the formula: only the terms of the rounds change

**Depends on.** D205 to D211; the repaired formula; the program of this session.

**Alternatives.** (a) Set phi to zero (the "rounds out" column of the stress report). (b) Change phi to g phi in
the round law and in r(m), and add the last alternate's own cost: a tail on the round's writing and its lane and
slot seconds; show g at 0, 0.25 and 0.5. (c) Also change the tries a place.

**Ruled out.** (a): it prices the alternate at nothing and its success at certain. (c): the baseline already has
one writer a place; the order of D206 moves which rung is used, and no measured figure says by how much the visits
change.

**Choice.** (b). Terms, from what to what:

| term | baseline | F3 | basis |
|---|---|---|---|
| share of places that fail a round | phi, 0.33 % (0.12 to 0.76 %) [fit] | g phi; g = 0.25, shown at 0 and 0.5 | [assumed]; bound 0.21 from 0 of 13 [c], 0.6 from the unit stage [m] |
| places written again a place left | 17 [fit, one round] | 17 for each unresolved place | unchanged |
| the alternate's time | none | 150 s start + 40 s + 3 checks, about 235 s on the test's codebase | [assumed from measured parts] |
| later plan request | at the size of the job [fit] | the same; apart: at the size of what runs again | [assumed], F4's term |
| tries, checks, looks a place | 1.05, 1.3, 1.5 [assumed] | unchanged | D206 |
| whole check of a failed round | 5.15 times a passing one [fit] | unchanged | field F1's term |

Speed-up, set-up included, median (10th to 90th) [c; kinds in the order like places, linked, need thought with
quick checks, need thought with slow checks]:

| lanes/slots | places | baseline | F3, g = 0.25 | floor, g = 0 | g = 0.5 | g = 0.25, amendment sized |
|---|---|---|---|---|---|---|
| 16/4 | 350 | 0.23, 0.49, 1.00, 0.68 | 0.25, 0.53, 1.12, 0.75 | 0.28, 0.58, 1.23, 0.80 | 0.24, 0.51, 1.07, 0.71 | 0.26, 0.55, 1.16, 0.77 |
| 16/4 | 1,000 | 0.23, 0.53, 1.15, 0.75 | 0.26, 0.59, 1.34, 0.83 | 0.28, 0.64, 1.48, 0.89 | 0.23, 0.53, 1.21, 0.76 | 0.27, 0.62, 1.44, 0.87 |
| 16/4 | 3,000 | 0.24, 0.58, 1.33, 0.81 | 0.26, 0.62, 1.48, 0.87 | 0.29, 0.68, 1.69, 0.95 | 0.26, 0.61, 1.43, 0.86 | 0.28, 0.66, 1.60, 0.92 |
| 50/16 | 350 | 0.37, 0.80, 1.40, 1.23 | 0.47, 1.04, 1.78, 1.53 | 0.50, 1.14, 1.92, 1.66 | 0.42, 0.93, 1.60, 1.39 | 0.47, 1.07, 1.83, 1.58 |
| 50/16 | 1,000 | 0.44, 1.05, 1.90, 1.60 | 0.53, 1.28, 2.30, 1.90 | 0.65, 1.59, 2.83, 2.30 | 0.46, 1.12, 2.00, 1.70 | 0.58, 1.39, 2.55, 2.07 |
| 50/16 | 3,000 | 0.54, 1.35, 2.49, 2.00 | 0.61, 1.53, 2.84, 2.27 | 0.79, 1.95, 3.65, 2.80 | 0.59, 1.48, 2.73, 2.18 | 0.73, 1.79, 3.40, 2.63 |

Bands at 3,000 places and 50/16, need thought with quick checks: baseline 1.64 to 3.84; F3 1.92 to 4.34; floor 2.47
to 5.34. Every band is in the program's output.

Minutes the kit saves against the plain session, median, baseline then F3 at g = 0.25 [c]:

| kind | one-hour job, 16/4 | one-hour job, 50/16 | six-hour job, 16/4 | six-hour job, 50/16 |
|---|---|---|---|---|
| like places (2,300; 14,300 places) | -186 to -166 | -53 to -40 | -950 to -856 | -136 to -74 |
| linked (822; 5,108) | -57 to -45 | -1 to +10 | -232 to -198 | +122 to +151 |
| need thought, quick checks (493; 3,065) | +1 to +10 | +22 to +26 | +87 to +107 | +207 to +225 |
| need thought, slow checks (493; 3,065) | -26 to -16 | +16 to +21 | -77 to -52 | +177 to +197 |

So the change is worth 4 to 14 minutes on the one-hour job and 19 to 62 on the six-hour job at 50/16; at the floor
10 to 34 and 39 to 138; with the amendment sized, 6 to 28 and 38 to 125.

Rounds [c]: a second round 64 %, 91 % and 100 % likely at 350, 1,000 and 3,000 places becomes 25 %, 52 % and 85 %;
runs past three rounds fall from 0.6 to 6.3 % to 0.1 %. The extra rounds' share of the kit's time at 50/16 falls from
30 to 37 % to 13 to 24 %.

**Why.** The series law is not removed; it is moved from phi to g phi: at 3,000 places and g = 0.25 a later round
is still 85 % likely. Two things decide what the change is worth on large jobs: g, and what a later round costs
(D208). The floor of the term is one round: the front, one writing, one whole check. No rule in the field takes the
term below that, and none reaches it unless every place left can be resolved in place; a fault in the plan cannot
(notes 4.3: versions agree on a misread specification).

**Rests on.** record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/fields/F3/f3-rounds.md` ;
record: `research-tree/build/units/formula-paper/REPAIR.md` ;
record: `research-tree/build/units/formula-paper/STRESS.md` ;
assumption: g and the alternate's time, as D207; places left fall evenly over the round's writing and are
independent of one another.

**Refuted if.** With the change built, the measured share of rounds that fail lies outside what g phi gives for the
measured g; or the alternate's tail is more than twice the computed 50 to 100 s at 50 lanes.

### D213. What must be measured before this is believed

**Depends on.** D212; the formula's section 10; CLAUDE.md rule 3.

**Alternatives.** (a) Build the pipeline with the change and run pairs. (b) Measure g and the alternate's time on
places first, with no pipeline; read the cause of each place left from the logs that exist; verify in the pipeline
once, with the other fields' changes. (c) Nothing until the joining session.

**Ruled out.** (a): a pair gives one total; a 1,000-place job shows about three places left. (c): g decides
whether this change is worth 4 minutes or 34 on the one-hour job.

**Choice.** (b), in this order; none is run here and each needs his word.

| | measurement | size | pipeline needed | settles |
|---|---|---|---|---|
| 1 | her run logs: why each of the 13 places left failed, by D204's classes | none | no | the share of places left that is request-side, a lower bound on g |
| 2 | on 40 to 60 places that one request and one remake leave (two codebases, the kinds of place of the unit stage): a full session on the reference copy, with a stronger model on the same view beside it | about 6 to 9 M tokens [mine: 50 to 150 K a place, from the unit stage's 50 K a landed place for its short session] | no | g, the alternate's time, and D206's order |
| 3 | the same places with their neighbours set back: checks that reach an unaccepted neighbour | machine time | no | D209: how often a check's path holds another place of the job |
| 4 | the repaired pipeline on jobs of 350 places or more, with the change | inside the formula's verification run | yes | the share of rounds that fail; the tail |

The formula's own list covers part of this: its row on one request a place with a second try (tries, and how tries
fail together) is measurement 2 without the session; its row on her logs is measurement 1. The plan's numbered
stages were not opened by this session; matching these four to them is left to the joining session.

**Why.** The input that moves the answer is measured where it arises (the formula's D183); g arises at single
places.

**Rests on.** record: `docs/program/hypotheses/KIT-SPEEDUP-FORMULA-HYPOTHESIS-2026-12-11.md` ;
record: `CLAUDE.md` ; record: `research-tree/build/FORMULA-PAPER-PLAN.md`

**Refuted if.** g measured on single places does not predict the share of rounds that fail in the pipeline within
the spread between two runs of one job.

## 5. Consistency across the decisions

- D205 moves the redundancy to the place; D206 and D207 say what that redundancy is, since a like try is not
  independent of the first; D210 keeps failures with one cause away from it. D209 removes the failures that were
  never the place's. None of the four needs another's assumption except g, which only D207 and D212 carry.
- D208 and D211 are what is left when D207 fails: a fault in the plan goes to the head, a place nobody finished
  goes with the job to one session. No path ends in a stand-in.
- The three limits of the final design stand: the person's files change once, behind the whole check; one writer
  per text (the last alternate's write set is its place); the budget (below).
- With the other fields: the last alternate uses a lane and check slots (F1, F4, F5): about three places in a
  thousand, about 12 s of lane demand and 9 s of slot demand at 1,000 places and 50/16 [c]. The whole check of a failed
  round and its search belong to F1; the size of a plan request to F4; the look on the alternate's result to F2
  (it gets the same row as any place).

## 6. What it costs elsewhere, on the seven measures

- **Time**: D212. **Throughput**: places landed a minute rise with it; nothing else changes.
- **Tokens** [mine, by hand from measured parts]: at 1,000 places about 3.3 uses of the last alternate, 0.2 to 0.5 M
  tokens, against 0.58 of a later round avoided (a plan request of about 146 K on the strongest model and some 20
  to 60 places at 32 to 38 K): 0.5 to 1.3 M. Level or a small saving; not a reason for the change.
- **Token cost**: the last alternate runs on the session's model; the avoided plan requests run on the strongest.
- **Efficiency**: tries on other models at the first try stay off (the audit's B3); voids use no try.
- **Quality**: the acceptance test of a place is unchanged for every rung, and the landing is unchanged. The new
  risk is a session that makes a check pass by writing outside its place; its write set is cut to the place and the
  rest becomes a need. Nothing faulty handed back is kept by D209 and D211; a partial hand-back is new, off unless
  set, and named.
- **Hallucinations**: the alternate's answer passes the same check of names; no change.
- **The share of jobs handed back**: as built 5 of 8; with D209, 7 or 8 of those 8 by the audit's estimate; with
  D211 a job is not handed back only when a plain session given the accepted work also fails.

## 7. The floor

One round. The field's laws allow recovery at the part to take the chance of a failed whole as near zero as the
alternates' joint failure share allows (notes 2.3) and no nearer: what all writers get wrong together stays
(notes 4.3, 4.4). For this pipeline that residue is the plan's own faults. The time floor of the alternate is its
overlap with the round: nothing when it ends before the round's writing does, its own length when the place failed
last.

## 8. What was read, what was not, and the limits

Read in full by this session: the brief; the results page; the audit; the formula hypothesis, its notes, the repair
and the stress reports; the final design's architecture; her report, looks, unit, needs and blockers files; the
nine texts of the notes' table, to the extents it states; both gate learning files.

Not read: chapter 9 of the systems textbook (fetched, left for the token cap); the final design's decision record
beyond its architecture file; the positions hypothesis beyond what the brief and the results page say of it; the
formula's plan of measurements; her run logs (on her machine).

Limits. One build, five jobs, one machine, one language. phi rests on four events, r on one round, g on none. The
joint table is 92 places of one codebase graded by the real commit's tests. The alternate's time is put together
from measured parts and was never run. The formula's figures beyond 352 places are outside the measured range.
Nothing here rules the family of methods in or out: it says which term changes, to what, and what would show it
wrong.

## 9. The one measurement that decides it

Measurement 2 of D213: a full session on the places one request and one remake leave. It needs no pipeline, and it
gives g, the alternate's time and the order of the ladder at once.

DONE
