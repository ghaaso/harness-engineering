# The kit's failed rounds, from their measured cause: a reasoned hypothesis (11 December 2026)

Written by session a67e6484 (kind analyse, Fable) on the brief
`research-tree/build/briefs/KIT-ROUNDS-REDO-2026-12-11.md`. The owner's words in its section 1 outrank this file.

**Standing. A count on four logged runs and a design on paper. No model was called, no pipeline built, no codebase
run, and he has not passed it.** Marks: [m] measured or counted from the logs by the programs named; [quoted] from a
text read in full; [mine] this session's reasoning; [assumed]. Four runs of one build on one codebase (Go, typed) on
one machine are what they are: what they do not show is said in section 8.

Not reached by a graph of thoughts: one session counted the logs with programs, read the teaching material itself, wrote the mechanisms and derived the decisions in the order of section 4; no separate thoughts were generated or scored.

The learning notes behind every decision: `docs/program/learning/MECHANISMS-FITTING-PARTS.md` ("the notes", with
entry numbers) and, for the sorting, `docs/program/learning/MECHANISMS-ARCHITECTURE-FLAWS.md` ("the method").
Programs: `kit-sandbox/scripts/v2/formula/fields/ROUNDS/`; outputs `kit-sandbox/runs2/formula/fields/ROUNDS/`.

## 1. What was asked

To redo the repair of the kit's failed rounds from their measured cause: establish from the raw logs what the
misfits between places were; sort the issue by its nature; learn how that kind of fault is handled; and repair it at
the level of the cause, for the kit of single places and for the units design.

## 2. The answer in short

1. **There was no misfit between places that had each passed.** Each of the three failed whole checks failed on one
   place that the round had left without an accepted change. The kit put that place's old text into the result
   beside declarations the plan had changed, and the build broke exactly there. The kit's own records said so before
   the whole check ran: it fails when, and only when, a left place is one whose old text no longer builds against
   the plan (3 rounds of 3 with such a place failed; 5 of 5 without passed) [m].
2. **What was written apart and accepted did fit**: 1,005 accepted changes in 8 rounds, and no whole check named
   one [m]. That is one typed codebase; at 95 % it still allows up to 3 misfits in 1,000 [mine, rule of three].
3. **The parts went missing, and mostly not through their writers.** Of 39 places left, 19 for certain and 4 more by
   every sign were right or untested text refused because their own check ran a test through a stand-in that
   crashes; 8 were asked for although the plan in force no longer had them; 4 needed the outline of code the plan
   did not give; 2 met a plan that contradicted an existing test or need; 2 are unexplained [m].
4. **Nature.** Not a flaw in fitting parts. One structural flaw (behaviour is checked at a point where the parts it
   runs through do not exist yet), two rules (a stale part is bound into the result; a whole check is run on a
   result known to be incomplete), faults of the build (the place list against the plan; the whole plan asked
   again), and one late feedback (a plan entry proved wrong is repaired at the round's end). All follow from one
   founding choice: the closed round, every place accepted alone and at once against a frozen copy, then all joined
   at once. In the discipline's words that is unit testing against stubs followed by a big-bang join.
5. **What changes.** A part is checked alone only on what can be decided alone (its fit to the declarations); its
   behaviour is checked where everything it runs through is real, in the order of use; no part made against
   declarations no longer in force is ever bound; a plan entry found wrong is changed at once, alone; a misfit is
   mended at the last thing joined. The units design needs the same at its seams, and its sentence "an unfinished
   unit's copy is simply not landed" reproduces the measured failure as it stands.
6. **Not known.** How often accepted parts misfit on other codebases and in languages without declared types; how
   long the chains of use among changed places are; what the 2 unexplained failures were; whether one writer with
   tools mends the places that are truly hard (the rounds design's open measurement).

## 3. The cause, counted

Per round (programs `left.mjs`, `count.mjs`; outputs `left.md`, `count.md`) [m]:

| run, round | places | accepted | left | left whose old text no longer builds against the plan | whole check | place at the failing lines |
|---|---|---|---|---|---|---|
| f1, 1 | 348 | 341 | 7 | 1 | failed (build, 9 s) | that place: a test helper, old call (int, map) against the new signature (string, int) |
| f1, 2 | 329 | 318 | 11 | 1 | failed (build, 23 s) | that place: the same signature, old call |
| f1, 3 | 17 | 16 | 1 | 0 | passed | |
| f2, 1 | 275 | 262 | 13 | 1 | failed (build, 40 s) | that place: old text uses a field the plan removed |
| f2, 2 | 13 | 9 | 4 | 0 | passed | |
| f2, 3 | 51 | 48 | 3 | 0 | passed | |
| f3 twice | 6, 5 | 6, 5 | 0 | 0 | passed | |

How each failing line was traced: the kit's own trace names the place as open and unaccepted in two of the three;
in the third (f1, round 1) the teammate's note 52 says an unaccepted place "kept its old call", and the column of
the error and the line count from that place's own check trace both give the helper beside the test she names. The
result is built from the code before the job, the plan's declarations and the accepted changes only; a left place
keeps its old text (her `pipe3.rs`, lines 1553 to 1567). The list of places whose old text no longer builds is made
by the kit before each round (its `snapshot` entry in the facts).

Why the 39 places were left (place-rounds; outputs `left.md`, `briefs.txt`) [m]:

| count | what the logs show | whose fault |
|---|---|---|
| 19 | the place's own check ran a test that crashed in a stand-in; the top frame is on the round's list of stand-ins (14 on a start-up test that was itself a stand-in, 4 on a stand-in helper, 1 on a stand-in test) | the check's surroundings |
| 4 | the same picture with the top frame cut from the log: the same output over tries by three models; two of the four accepted with text of the same size in another round | by every sign the same |
| 2 | a crash inside one function of 14,600 tokens, written whole by every writer | not in the logs |
| 8 | the round asked for a place the plan in force no longer had or had renamed (7 of them after the head wrote a second design) | the program's list of places |
| 4 | the writer needed the outline of code outside the job that the plan did not give; one widening did not bring it | the plan, and a writer that cannot look |
| 2 | the plan contradicted something it did not list: an existing test that demands the behaviour the plan removed (the third writer said so); a plan rule against what one place needs | the plan |

What a place's own check could see. It ran on the frozen copy with that one change: build and types of the place's
package, test files included, and the tests that reach the place where there were any (tests ran for 276 of the
1,005 accepted changes; 729 were accepted on build and types alone) [m]. In all three failed rounds that check did
its part: it refused the place's new text, twice for a stand-in's crash and once because the plan was wrong. No
check failed to see a misfit; the misfit was made afterwards, by binding the old text.

Does the positions rule predict it. The rule (a place depends on its neighbour's outline, not its inside, with four
cases where the inside is read) says that a changed outline touches every reader of it. The three places were such
readers and the kit had them on its list: predicted, and handled as the rule says, up to the point where they were
left. What the rule does not speak about is checking: a test that runs through a neighbour's body reads that body
when it runs, whatever the outline says. The rule's fourth case (a test that asserts a body's exact output) is the
nearest it comes; the 23 stand-in failures are a wider case, a test that merely passes through.

## 4. The graph of decisions, and the decisions

D250 (the cause) decides D251 (the classical problem) and D252 (the nature). D251 and D252 decide D253 (what must
hold before parts are written apart). D253 decides D254 (what is checked alone and what in order), D255 (no stale
part is bound) and D256 (the plan under change control). D254 to D256 decide D257 (what is done again). D253 to D257
decide D258 (the units design). All decide D259 (the measures and what is measured).

### D250. The cause as measured: a round fails on a missing part, not on parts that misfit

**Depends on.** The brief's step 2; the raw logs; the teammate's code and notes for what each log entry means.

**Alternatives.** (a) The reading in force: the rounds failed at the whole check on build and type errors between
places that had each passed their own check; none failed on a place left. (b) The rounds design's premise: a round
fails when a place is left. (c) What the logs give: every failed whole check is the old text of a left place
bound beside a changed declaration; whether the whole check fails is fixed by two lists the kit holds before it
runs; and a left place sends the job into another round by the kit's own rule whether the whole check passes or not.

**Ruled out.** (a): each failing line lies in a place with no accepted change (section 3); no whole check named an
accepted place. (b) as the whole story: right on what ends a round, silent on why places are left, and its size
(a share of 0.33 %, fitted) is not what was counted (39 of 1,044, 3.7 %).

**Choice.** (c). The line of `research-tree/build/KIT-CURRENT-FACTS.md` on why rounds failed is to be replaced by
it; so is the note at the top of the rounds design that calls its premise overturned.

**Why.** Three independent signs agree for each failure: the kit's own trace, the round's list of left places, and
the list of old texts that no longer build. A cause that explains several observations at once outranks one cause
for each (the method, 3.5). The earlier reading took the kind of the error message (a type error) for the kind of
the fault.

**Rests on.** record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/fields/ROUNDS/count.md` ;
record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/fields/ROUNDS/left.md` ;
record: `research-tree/build/KIT-ROUNDS-REDO-STATE.md` ; record: `research-tree/build/units/kit-v3-audit/AUDIT.md`

**Refuted if.** A reader of the same logs finds a failed whole check whose failing line lies in a place that had
an accepted change in that round; or logs of other runs show whole checks failing with no place left.

### D251. The classical problem: parts built apart against an interface, and how they are joined

**Depends on.** D250; the notes, sections 1, 3, 4 and 5.

**Alternatives.** (a) Fault tolerance: a whole that needs every part (the rounds design's frame). (b) Merging of
changes made side by side. (c) Integration: parts developed apart against an interface, checked alone against
stand-ins, then joined.

**Ruled out.** (a) as the frame: it explains what a missing part costs, not why parts go missing; it stays as the
frame for D257. (b): the places never overlap in text, and the library's figures on merges are for work with no
interface fixed first (the notes, 6.3).

**Choice.** (c). In its words the kit as built is: an interface written first (the plan); every part checked alone,
its types against the interface (separate compilation) and its behaviour by tests run against stubs; all parts
joined at once (a big-bang join); and no check of configuration consistency, so a part made against the old
interface can be bound with the new one.

**Why.** Each measured group has its named place there. The 1,005 that fitted: separate compilation holds where every
part is checked against the same declarations (the notes, 3.1). The 23 crashes: a test through a stub can only test
paths that do not need the stub's answer (5.1), and a stub that fails is a message about the surroundings (5.3). The
3 failed whole checks: an inconsistent configuration, which "cannot be determined by a compilation" of the stale
part alone and has to be refused "before execution is attempted" (3.2). The 14 plan faults: integration faults are
"often traceable to incomplete or misunderstood interface specifications" (2.2). The all-at-once join: "minimum
observability, diagnosability" (4.1), which is what the kit's split through 341 changes met when it named nothing.

**Rests on.** record: `docs/program/learning/MECHANISMS-FITTING-PARTS.md` ;
record: `docs/program/learning/MECHANISMS-CODE-POSITIONS.md`

**Refuted if.** A group of the measured failures has no place in this frame and is explained by another.

### D252. The nature of the issue: one structural flaw, two rules, faults of the build, one late feedback; no flaw in fitting

**Depends on.** D250, D251; the method, sections 2.1, 2.2 and 2.6.

**Alternatives.** (a) One architectural flaw: parts written apart cannot be made to fit, so the unit of work must
change. (b) Faults of the build only (the audit's reading of the stand-ins). (c) Each issue sorted by the smallest
change that removes it, and the founding choice each follows from.

**Ruled out.** (a): the parts that were accepted fitted; no measured failure is a misfit of two accepted parts.
(b): the design is silent on how a place's tests can run while its neighbours are unwritten, so the stand-ins are
an answer to a gap of the design, not a departure from it; conforming the build to the design cannot remove what
the design does not settle.

**Choice.** (c):

| issue | size | kind | the smallest change that removes it |
|---|---|---|---|
| a place's behaviour is checked where the parts its tests run through do not exist yet | 23 of 39 left places; behind 2 of 3 failed whole checks | structural: a check at the wrong point of the flow | run behaviour checks where those parts are real; keep the check of types where it is |
| the old text of a left place is bound beside changed declarations | 3 of 3 failed whole checks | rule | bind only parts made against the declarations in force |
| a whole check is run on a result known to be incomplete, and its message goes to the head as "the whole result" | 3 whole checks; one new design, 329 of 348 places again | rule, with a fault of the build (the audit's B2) | no whole check before the configuration is consistent; a left place is answered at the place |
| the round asks for places the plan in force does not have | 8 of 39 | fault of the build | make the list of places from the plan in force |
| the writer cannot look up an outline the plan left out | 4 of 39 | follows from the worker that holds nothing and has no tools (the architecture design's root) | a writer that can read; inside the kit of single places, a widening that can serve any name |
| a plan entry proved wrong waits for the round's end and the whole plan | 2 of 39; behind 1 of 3 failed whole checks | structural: a late feedback | the entry is changed at once, alone |

The founding choice they follow from: the closed round, in which every place is written and accepted alone, at
once, against one frozen copy, and all are joined at once. It demands that every check be decidable for a place
alone. Types are; behaviour that runs through another changing place is not.

**Why.** The test of the method (2.6): is a cost demanded by the problem or by an earlier choice. That tests
spanning two changing places need both is the problem's. That they are asked of each place alone, before the other
exists, is the round's. The repair therefore changes the round, not the tests and not the worker.

**Rests on.** record: `docs/program/learning/MECHANISMS-ARCHITECTURE-FLAWS.md` ;
record: `research-tree/build/units/kit-v3-audit/AUDIT.md` ;
record: `docs/program/hypotheses/KIT-ARCHITECTURE-FLAWS-HYPOTHESIS-2026-12-11.md`

**Refuted if.** With behaviour checked on real parts and stale parts never bound, rounds still fail at a share near
the measured 3 of 8 for reasons not in the table.

### D253. What must hold before two parts are written apart so that they fit

**Depends on.** D251, D252; the notes, sections 2, 3 and 8.

**Alternatives.** (a) Every shared decision for every place, written first (the kit's plan). (b) Nothing first; fit
is found at the join. (c) Four conditions, each tied to what can be decided when.

**Ruled out.** (b): every misfit shows at once at the end (the notes, 4.1). (a) as sufficient: it was in force and
14 of 39 left places trace to the plan itself.

**Choice.** (c). Before parts are written apart:
1. Every declaration that crosses between them is fixed and built as stubs together with the unchanged code, test
   files included. (In force in the kit; it caught two plan faults before any writing in the logged runs.)
2. Every behaviour that crosses is either unchanged, or is a line of the plan that names its dependents, callers and
   tests alike, and says what becomes of each.
3. Each part is judged alone only on what can be decided alone.
4. Nothing is bound into a result unless it was made against the declarations in force.

**Why.** 1 is separate compilation's own condition (3.1). 2 is the part of an interface that is "more than just
method signatures" (2.2), and a removed promise touches every user of it, tests included (2.3). 3 and 4 are D254
and D255. None is a rule round a misfit: each states when a kind of fit can be known.

**Rests on.** record: `docs/program/learning/MECHANISMS-FITTING-PARTS.md` ;
record: `docs/program/hypotheses/KIT-POSITIONS-HYPOTHESIS-2026-12-10.md` ; assumption: condition 2 can be met only
as far as a program can list the tests that reach a place; a test's dependence on one behaviour is not readable
from the index.

**Refuted if.** Parts made under all four misfit at the join more often than the bound the logs leave (3 in 1,000
accepted parts).

### D254. A part is judged alone only on what can be decided alone; behaviour is judged where what it runs through is real

**Depends on.** D252, D253; the notes, 3.1, 4.2, 5.1 to 5.4; the method, 2.5 (a contradiction is separated, not
traded).

**Alternatives.** (a) As built: every check for a place at once, on a frozen copy with crashing stand-ins.
(b) The rounds design's D209: the same, but a check whose path meets a stand-in is void and the place waits for
that neighbour. (c) Stand-ins that answer (fakes) written for every changed place. (d) Two judgments separated in
time. At once and for every place side by side: form, and build and types of its package against the plan's
declarations, with the tests that reach no other place of the job. Then, on one accepted copy: places are joined in
the order of use among the job's places, used before user, a ring of use as one batch; after each batch the tests
that have just become wholly real are run on that copy. A stand-in's body is never run; reaching one is a fault of
the order and is charged to the program.

**Ruled out.** (a): 23 of 39 left places. (c): a faithful stand-in of a part that is being written at the same
moment cannot exist, since only its owner knows its behaviour and it has none yet (5.2); and each would be one more
thing to write and to get wrong. (b) is (d) seen from the failure: it voids and waits after the crash; (d) orders
the checks so that the crash cannot arise and no try is spent.

**Choice.** (d).

**Why.** The two demands, accept every place at once and judge its behaviour through its neighbours, need not hold
at the same time: separated in time, each is met in full (the method, 2.5). Joined from the leaves of the "uses"
relation "we never need stubs" (4.2), and existing tests are the drivers. A failure after a batch points at that
batch: the copy before it passed, so the split by halves is valid, which it was not on a base full of stand-ins
(6.4). The check of types keeps the whole width; only the behaviour checks follow the order, and in the logged
rounds the order among the job's places was at most four levels deep [m, the `levels` entries of the facts].

**Rests on.** record: `docs/program/learning/MECHANISMS-FITTING-PARTS.md` ;
record: `docs/program/learning/MECHANISMS-ARCHITECTURE-FLAWS.md` ;
record: `docs/program/hypotheses/KIT-FIELD-3-ROUNDS-HYPOTHESIS-2026-12-11.md` ;
count first: on real jobs, the length of the longest chain of use among the changed places and the share of places
whose tests reach another changed place (the logs give levels for five rounds only).

**Refuted if.** The chains of use among changed places are so long that the behaviour checks in order take longer
than the rounds they save; or tests run on real joined text still fail on places whose text is right in more than
a few cases in a thousand.

### D255. No part made against declarations no longer in force is bound; no whole check on a result known to be incomplete

**Depends on.** D250, D253; the notes, 3.2.

**Alternatives.** (a) As built: a left place keeps its old text in the result and the whole check finds out.
(b) Put a stand-in there and refuse the result (the kit does this for new places). (c) Keys: every plan entry that
declares something has a fingerprint of its text; every accepted change and every unchanged reader keeps the
fingerprints it was made or last built against; a result is put together only when every reader of a changed entry
holds the current fingerprint. A place whose old text does not build against the plan and that has no accepted
change makes the configuration inconsistent: it is open, the whole check is not run, and the place is answered
under D257.

**Ruled out.** (a): 3 of 3 failed whole checks, each known beforehand. (b): it refuses, which is right, and says
nothing about which accepted changes an amended entry has made stale; the kit found those by searching texts for a
name.

**Choice.** (c).

**Why.** An inconsistent configuration is the one fault that checking each part alone cannot find, and the
discipline's answer is a guarantee, not a search: the key is compared before binding, "before execution is
attempted" (3.2). A fingerprint of the entry's own text invalidates nobody when an entry is changed and changed
back. The same keys are what an amendment needs (D256) and what the architecture design already asks of its seams.

**Rests on.** record: `docs/program/learning/MECHANISMS-FITTING-PARTS.md` ;
record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/fields/ROUNDS/count.md` ;
record: `docs/program/hypotheses/KIT-ARCHITECTURE-FLAWS-HYPOTHESIS-2026-12-11.md`

**Refuted if.** A result that passes the key comparison fails to build for a reason the keys could have named; or
the keys call so many accepted changes stale after a small amendment that more is made again than a text search
would have asked for.

### D256. The plan is an interface under change control: dependents named when it is written, one entry changed at once when it is found wrong, risky entries first

**Depends on.** D252, D253; the notes, 2.3, 2.4, 4.4, 7.1 and 7.2; the rounds design's D208 and D210.

**Alternatives.** (a) As built: the plan is closed while a round runs; what is found goes to the head at the
round's end, which is asked for the whole plan again. (b) The rounds design: amendments of the contested entries
when the round closes. (c) Three things. When the plan is written, a program lists for every entry that changes a
declaration or removes a behaviour its dependents from the index, callers and tests, and the plan is not released
while one is undisposed. When a place's check fails on an existing test the plan did not list, or a writer answers
that the plan is silent or contradicts itself, that is a request against the named entry, raised at once: the head
changes that entry alone, its fingerprint changes, and only its holders are made again. And the places under
entries that change behaviour with existing tests are written and checked first, before the width.

**Ruled out.** (a): one such fault cost a round of 69 minutes and a new plan request [m]. (b): right in size, late
in time: the entry stays wrong while every other holder of it is written.

**Choice.** (c).

**Why.** An interface fixed first will be found wrong somewhere ("avoidable only rarely", 2.1; "prepared to go back
and revise", 7.1); the discipline's handling is a request with an impact that is evaluated (7.2), not a new
baseline. A removed promise touches every user of it (2.3), and a test is a user. Bad news is sought early (4.4):
in f2 the place that proved the plan wrong was written with 274 others; first, it would have cost one place.

**Rests on.** record: `docs/program/learning/MECHANISMS-FITTING-PARTS.md` ;
record: `docs/program/hypotheses/KIT-FIELD-3-ROUNDS-HYPOTHESIS-2026-12-11.md` ;
record: `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/fields/ROUNDS/left.md` ;
assumption: a head asked about one entry answers about one entry; the one time it was asked about "the whole
result" it wrote a new design, and what it does when asked narrowly was never seen.

**Refuted if.** Amendments of single entries regularly change the fingerprints of entries they were not asked
about; or the entries-first places do not surface plan faults earlier than the width would have.

### D257. What is done again when a misfit is caught: the last thing joined, mended in place by a writer that can run

**Depends on.** D254 to D256; the notes, 4.6, 6.4 and 7.3; the rounds design's D204, D207 and D211.

**Alternatives.** (a) The round again, after a new plan. (b) The place again by like requests. (c) By where it was
caught. At a place's check of types: the place, told the message (as now). At a join: the copy goes back to the
last state that passed; the failure is sorted first, a part's own fault or the interface's (D256); a part's own
goes to one writer with tools on the accepted copy, whose write set is that place and whose result passes the same
checks. A place still open when all else is joined: the same writer. Nothing is handed back while a place is open.

**Ruled out.** (a): the measured loss. (b) for what like tries already failed: three models wrote the same text
and met the same output in every one of the 23 cases; the try was not what was wrong.

**Choice.** (c). The rounds design's D207, D208 and D211 are kept as they stand: the logs restore its premise. Its
D209 is replaced by D254 and D255. Its sizes (the share left, the chance of a second round) are to be computed again
from the counted shares: with the stand-in failures and the build's faults gone, what is left is 6 to 8 places in
1,044 (0.6 to 0.8 %) [m, computed].

**Why.** A failure at a join is either a part's or the interface's (4.6), and each has its owner. Going back to the
last state that passed is the fastest safe step (6.4). A part that cannot be made under its contract is reported to
whoever holds the contract; it is never passed on in an older form (7.3). The writer with tools can read the
outlines the plan left out (4 of the residual places) and run tests on real text.

**Rests on.** record: `docs/program/learning/MECHANISMS-FITTING-PARTS.md` ;
record: `docs/program/hypotheses/KIT-FIELD-3-ROUNDS-HYPOTHESIS-2026-12-11.md` ;
record: `research-tree/build/units/kit-v3-audit/AUDIT.md` ;
count first: on the places like requests leave, the share one writer with tools finishes (the rounds design's own
measurement; nothing in the logs gives it).

**Refuted if.** The writer with tools finishes fewer than four in ten of the places left for reasons other than
stand-ins; or mending at joins takes longer than the writing of the round.

### D258. The units design: the same four conditions at its seams, and three changes to it

**Depends on.** D253 to D257; the architecture design's D243, D244 and D245.

**Alternatives.** (a) The units design as written. (b) The same with the conditions of D253 applied where two units
meet.

**Ruled out.** (a) in three points. Its D245 says "there are no stand-ins: an unfinished unit's copy is simply not
landed": then the unfinished piece's old text stands in the result beside changed seams, which is the measured
failure. A unit is a session with tools working "against the accepted work and the seams' stubs": it will run its
tests, some of them through another unit's piece, and meet old text or a stub there, as the places did; a session,
unlike a request, may then mend what is not wrong or write outside its piece. And its join names "one mending
session" for a fault a unit just landed could mend with its window still warm.

**Choice.** (b):
1. At the cut a program lists the tests that run through more than one unit's piece. Each unit is told which of its
   tests are such: they are not its to pass alone and not its to change. A unit is done when its piece builds
   against the seams and the tests wholly inside its piece and the unchanged code pass.
2. Landing has two steps. Fit: a finished unit lands in any order once the key comparison of D255 holds for its
   seams. Behaviour: the tests across seams run on the landed state as soon as every piece they run through has
   landed, used before user; a failure there goes back to the unit just landed, which is still open, before any
   other session.
3. A unit that does not finish leaves the configuration inconsistent wherever its old text does not build against
   the seams (the cut knows these from the stub build). Its piece is run again, cut smaller or given to the mending
   session before any whole check; the whole check runs once, on a consistent state.
4. A seam found wrong is a request against that seam at once, as D256; the design's keyed amendments are that
   mechanism and stay.

**Why.** What was measured between places holds between units by the same reasoning, with fewer borders and a
writer that can read: the missing-outline group disappears by construction, the other groups do not. Seam faults
are still found when the second of two units lands (the design's own argument), and now the test that finds them
was named beforehand.

**Rests on.** record: `docs/program/hypotheses/KIT-ARCHITECTURE-FLAWS-HYPOTHESIS-2026-12-11.md` ;
record: `docs/program/learning/MECHANISMS-FITTING-PARTS.md` ; record: `research-tree/build/KIT-UNITS-TEST-STATE.md` ;
assumption: a session told that a test crosses a seam leaves it alone; no session has been observed under that
instruction.

**Refuted if.** In the test by hand the failures at the join are of a kind outside the four classes of D259's
sheet; or units told about seam tests still change them or write outside their pieces.

### D259. The effect on the seven measures, and what has to be measured

**Depends on.** D250 to D258; the brief's step 6; the emulator's brief; the test by hand.

**Alternatives.** (a) Compute a gain with the formula. (b) State the direction on each measure, name what must be
measured with its size, and say which of it the test by hand and the emulator give.

**Ruled out.** (a): the formula's structure is wrong exactly on why a round fails, and a figure from it would be
called an estimate of nothing measured.

**Choice.** (b). Section 6 has the measures and section 7 the measurements. For the emulator: a round's whole check
fails when a left place is one whose old text no longer builds; a left place alone starts another round; the shares
of the six groups of section 3 are its inputs for the kit as it ran; with D254 to D257 the stand-in group and the
list group are zero and what is left is mended in place.

**Why.** Every number in this file is a count on four runs; the design's worth is decided by the measurements of
section 7, each made where its term arises.

**Rests on.** record: `research-tree/build/briefs/KIT-EMULATOR-2026-12-11.md` ;
record: `research-tree/build/units/formula-paper/C1-LOGS.md` ; record: `research-tree/build/KIT-CURRENT-FACTS.md`

**Refuted if.** An emulator fed the six shares does not reproduce which of the eight logged rounds failed.

## 5. Consistency across the decisions

- D250 to D252 are the diagnosis; D253 states the conditions; D254 to D257 are the repair for the kit of single
  places; D258 carries it to the units design; D259 says what it is worth and what is measured. No decision of the
  repair uses a cause the diagnosis did not count.
- D254 and D255 are the two halves of one sentence of the discipline: check alone what can be decided alone, and
  never bind what was made against another interface. D256 is the same sentence for the interface itself.
- None of D254 to D257 is a guard round a misfit. Each moves a check to the point where its inputs exist, or
  replaces a search by a comparison of keys, or shortens a feedback. The crashing body of a stand-in is kept only as
  a tripwire for a fault of the order.
- The rounds design is not overturned by the logs but restored in its premise; D257 says which of its decisions stay.
- This file does not choose between the kit of single places and the units design (the architecture design's D241 is
  open for the owner). What it adds to that choice: the measured rounds do not show that single places cannot be
  made to fit; they show that the round as built could not tell a missing part from a wrong one.
- The three limits of the earlier designs stand: the person's files change once, behind the whole check; one writer
  for each text; nothing unfinished is handed back.

## 6. The seven measures (directions; nothing here is measured)

| measure | the kit of single places with D254 to D257 | the units design with D258 |
|---|---|---|
| throughput | rounds beyond the first only for plan changes; behaviour checks follow chains of use | the join no longer waits on a failure known beforehand |
| efficiency | no tries spent on a stand-in's crash (in the logs: three to four writes, checks and looks for each of 23 places a round) | no unit spends turns on tests it cannot pass alone |
| token count | fewer writes and looks; one writer with tools for 6 to 8 places in 1,000 | the list of seam tests is a program's; one more paragraph a unit |
| token cost | as tokens; no new model role | as tokens |
| time taken | the lost rounds of the logged runs (64 and 69 minutes, and the 87 that followed a new design) do not arise from these causes; the order adds serial steps, at most four levels deep in the logs | a seam fault is met when the second unit lands, by a named test |
| quality | every behaviour check runs on real text; the whole check stays, on a consistent state | the same; seam tests cannot be weakened by a unit |
| hallucinations | a writer is never told its right text failed; a plan entry proved wrong is corrected before 274 others are written under it | a session is told which failures are not its own |

## 7. What has to be measured, each with its size

| | measurement | size | gives |
|---|---|---|---|
| 1 | the cause of each failed round, per place | done here: programs on the logs, no tokens | D250, section 3 |
| 2 | on the logged jobs and on recorded real changes: the share of changed places whose tests reach another changed place, and the longest chain of use among changed places | a program on the kit's map and on the recorded changes; no tokens; the map of the logged runs is on the teammate's machine, the recorded changes are here | D254's cost |
| 3 | the emulator fed the six shares: does it give which rounds failed; then the kit with D254 to D257 | inside the emulator's own cap; no new tokens asked here | D259 |
| 4 | in the test by hand: every failure at the join sorted on one sheet: a type misfit between finished units; a test across a seam; a stale piece; a seam found wrong | no added tokens: a column in its result | D258; the first real figure for misfits between parts written apart by sessions |
| 5 | one writer with tools on the places like requests leave | the rounds design's measurement; model tokens, his word first | D257 |
| 6 | misfits between accepted parts on a second codebase, and on one without declared types | needs the single-place requests rebuilt here first; not sized here | the bound of D253 |

The test by hand already gives row 4 and the seams' counts; the emulator gives row 3. Rows 5 and 6 need his word.

## 8. What was read, what was not, and the limits

- Read in full: the texts of the notes' table; the brief; the current-facts file; the method notes; the positions
  notes and the positions design's D157; the rounds design's sections 1 to 4 up to D211; the architecture design's
  D240 to D249; the audit; the log tables; the teammate's `pipe3.rs` at the lines named in the state file, her
  `bench3.rs` check and her note 52; and, before this file was placed, the two learning files on models and data
  (no decision here rests on an entry of them: this design holds no model and no data pipeline).
- Not read: the positions recheck beyond its headings (its D170 is on the test side); the architecture design's
  sections 3 and 6 to 9; the other four field designs.
- The logs are four runs of one build on one typed codebase on one machine. They do not show: any other language;
  what happens in a job with long chains of use; a whole check that passes its build and fails a test because of two
  accepted places (a failed whole check stops at its first failed step, and none got that far); the top of the
  crash traces in six place-rounds (the logs keep only the end of a check's output).
- "Accepted parts fitted" means no whole check named one. Faults that no test and no type holds were not counted
  here; the second model's look flagged 4 real changes in the four runs, one of them a caller that repeated what
  its callee's contract said callers must not do.
- No text read treats code written by models or writers that hold nothing; every transfer is marked [mine].
