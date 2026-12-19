# The kit, designed again from the fields: a reasoned hypothesis (8 December 2026)

Written by session e3c014fe (Fable, effort max), stage 4 of the redo round, on the brief
`research-tree/build/briefs/KIT-REDO-DESIGN.md`. His words for the round are in `research-tree/build/KIT-REDO-STATE.md`
("His words for this round") and in `docs/program/KIT-V2-DIAGNOSIS-2026-12-07.md` section 0. They outrank this file.

**Standing. Nothing here is built, run, simulated, tried or tested.** It is a design with its reasons: a hypothesis.
Every size given for the kit is a derivation from a law with numbers that are named; none is a result. Figures
introduced with "illustration" use assumed inputs to show a law's shape; they are not estimates. He has not passed it.

Not reached by a graph of thoughts: one session reasoned through a graph of decisions in dependency order, in one line; no separate runs generated or scored thoughts, and nobody outside this session has attacked it.

The picture: `docs/program/hypotheses/kit-redesign/kit-redesign.png` (editable: `kit-redesign.drawio` beside it).
This session's state, with every text it opened and the lines: `research-tree/build/units/kit-redo/DESIGN-STATE.md`.

**How each statement is known.** A mark follows a statement or a group of statements.
- [opened] I opened the text at the place named, in this session. Texts are under
  `C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\` unless a folder of the earlier round
  (`kit-arch-2026-12-01\`) is named; line numbers are those of the file named in the state file.
- [account] taken from a field account of this round or the earlier one; I did not open the place. No choice below
  rests on such a statement alone.
- [bank] a rule of the designers' learning bank (the notes file, section 2), written by an earlier session from texts
  it read; I read the rule, not the text.
- [library] an entry of this repository's record book, opened by its id. [record] another file of this repository.
- [platform page] the product's own documentation as kept on disk, read at the lines named; not exercised unless said.
- [mine] my own step: an inference or arithmetic that no text states.

Contents: 1 what he asked for · 2 the method · 3 the frame: floors and the kit's own quantities · 4 the design in
twelve sentences · 5 architectures of different kinds, side by side · 6 the graph of decisions, and the decisions ·
7 consistency across the decisions · 8 the system as a whole · 9 the seven measures together · 10 what is expected,
and how that is known · 11 what is measured first, and what ends the design · 12 set against what shipped ·
13 how this design was kept clear of each named mistake · 14 the weakest points · 15 what was not read

---

## 1. What he asked for

Of the design that shipped (7 December): "so generic and so simplistic", where it "should have been the complete
opposite, with none of the cons and very extreme high level of pros that we could even have published". Of this
stage: "one Fable 5.2 Max session, start a new redesign with none of the mistakes that we had previously made, and
actually do it properly this time and get those extreme results that are in those fields and be able to transfer
them into results from our here fields". On 2 December he asked for "speed, throughput, and cost" together, and said
the work had not reached "DNA processes, like running massively parallel, extremely fast, large scale".

On 9 December, relayed by the session before this one after it told him the field on the structure of code has no
account: "this means reading through structure of code is essential?" and "Then work out some way for like to make
up for that, for the like that round that needs it, reads the structure of code thing and actually makes a proper
correct architecture, man." What this session read of that field, and what it did not, is in section 15; the two
decisions that lean on it (D113, D114) say so.

The diagnosis found the fields' principles present in the shipped design in the form a session can do today, with
what made them extreme (very many workers, cheap enough to waste, independent of each other, working from a complete
template, with known sizes) written off as not holding for sessions. This document takes those five things as things
to make. Each part below names the mechanism it comes from, the condition under which that mechanism holds, its size
in its own field, and its size in the kit as a derivation, with the measurement that gives each missing number.

---

## 2. The method

The stage before chose a method for carrying a mechanism across fields (`units/kit-redo/TRANSFER.md` section 1). I
checked it at its sources and keep its core: the unit is the mechanism with its law; the features the law depends on
become requirements on a target that is made, not found; each requirement is sorted by who holds it (the problem,
the platform, a choice of the kit); a size is a derivation; each limit is asked what it costs. The sources say what
it claims: "There must be a clear connection, in the source domain, between the known similarities ... and the
further similarity that is projected"; "there must be no critical disanalogy" (the analogy article, lines 1253 to
1262) [opened]; the designer has "limited freedom" with given sensors and "significant freedom" when process and
controller "are designed simultaneously" (the limits chapter, lines 53 to 68) [opened]; restate a mechanism "without
using biological terms but staying true to the science", and ask of the result "Does it give you new insights or
simply validate existing design approaches?" (the abstraction page, lines 62 to 71) [opened]; fixation is "a
restricted exploration of the design space due to an unconscious bias resulting from prior experiences, knowledge or
assumptions", found in practice as "the repetition of features from a prior solution" (the fixation study, lines 280
to 282, 675 to 677) [opened].

Five changes, each from the material.

1. **Two kinds of carrying are kept apart.** The article's strongest form: if the outcome is a function of named
   factors and source and target agree on all of them, the outcome follows (lines 1469 to 1479) [opened]. Its own
   caution: such a rule is "at least as difficult" to justify as the analogy, because "we are not even aware of all
   relevant factors" (lines 1499 to 1518) [opened]. So: where a field's law is arithmetic (the bound on speed from
   the serial share; the product of what independent looks miss; the chance that one of M tries passes; the load of
   a loop; the sum of a growing window; the cascade of the pinch), the outcome follows in the kit once the law's
   premises are given to the kit, and only the premises are in doubt; they are measured. Where a field's figure is
   a measured case (92 % use of processors; 20 to 30 % of prepared starts used; 98 % of failures removed), the
   figure stays the field's. Only the arrangement is carried, as worth testing [mine].
2. **Floors first.** The chemistry field computes the least any design could need before a design exists. That is
   used here as method: for each of the seven measures the bound is written first (section 3), and a part is in the
   design only if it moves a measure towards its bound.
3. **Whole architectures of different kinds are set side by side** (the bank's method, M4; rules A5, A13, A25) [bank],
   not only mechanisms in groups (section 5).
4. **The whole is reviewed as stocks, flows and loops**, with the regime of the line, the joins, and what a
   persistent fault spoils (rules P24, P28, P53, P65) [bank], and the measures are weighed by which limit is active
   (the control course's priority list) [opened] (sections 8 and 9).
5. **The order of work is the device against fixation.** The twelve parts of the derivation were written into the
   state file before the shipped architecture was opened in this session. The comparison is section 12; every
   feature that repeats the shipped design is named there with the law that puts it there.

---

## 3. The frame: floors, and the kit's own quantities

**The function**, one level above "organise sessions": from a request and a codebase at a fixed base, produce a
change that meets the request and breaks nothing a check can see, and hand it back. Do only the work a correct
change needs, each piece once, all at once, and show it.

**Four amounts describe a job** [mine]: U, the distinct text a model must read to decide the change; W, the edits
that must be written; the depth, the longest chain of decisions that truly need an earlier decision's result; the
number of places changed.

| measure | the floor any arrangement meets | where a session as shipped stands against it, and how that is known |
|---|---|---|
| token count | about U + W + the looks, each token once | a session pays the sum of its windows: 97 % of all tokens re-read a window (two other repositories) [library t1-0108]; 13 tokens spent per token taken in on Fable and 32 to 39 on Opus, reading sessions of this round [record] (the round's state file, its log of 7 December) |
| token cost (what the plan's meter charges) | fresh U on the weakest model that passes each part, plus W, plus the looks | the weekly meter follows fresh tokens; a cached re-read weighed about 1 % of a fresh one [library r57-0175]. What a coding job spends fresh beyond U and W (reads that were not needed, the same text read fresh by several helpers, a stronger model than the part needs, cache lapses, redone work) is not measured |
| time taken | depth × one request-time + one whole check, everything else at once; bounded by 1/(s + (1 - s)/p), s the share in steps every piece passes one at a time | a session is one line: requests in series. s under any cut: never measured |
| throughput | per job it follows time; across jobs it is the window over the cost per job | bounded by the meter, so by fresh tokens per job |
| efficiency | the floor over what was spent, per measure | no floor is computed today |
| quality | the fault share of raw work times the product of what each independent look misses | the writer checks its own work: in this repository's build all 7 units later contradicted had passed their worker's own tests [library t7-0101, t7-0103] |
| hallucinations | names and statements not found in the given text or in a run: zero where a program can test them | counted nowhere today |

**The kit's own quantities, and how each is known.**

| quantity | value | how it is known |
|---|---|---|
| what a token weighs on the weekly meter | per million fresh: Fable 1.48, Opus 0.43, Sonnet 0.16, Haiku 0.35 points; per million cached re-read 0.0046. Against Opus: Fable 2.7 to 5.6, Sonnet 0.15 to 0.51, Haiku 0.15 to 0.82; a cached re-read 0.1 to 3.3 % | measured here once: 132 timed readings of one week, whole-percent readings, a fit (`research-tree/build/ROUTER.md` section 2) [opened]. Output is not separated from other fresh tokens. The five-hour meter and the Fable meter are not separated. The stage before held this as not known |
| a request reads a prefix another request wrote | yes for a fork ("inherits the parent's system prompt, tools, and conversation history exactly, so its first request reads the parent's cache") and for workflow agents of one kind (all but the first are held "until the first agent's response begins") | [platform page] the prompt cache page, lines 343 to 347; the workflows page, lines 350 to 354. Seen here once: a fork's first message read 128,000 to 142,000 tokens from the cache and created 10,000 to 12,000 (three pairs, one model; `research-tree/build/units/kit-speed/MEASUREMENTS.md` section 6) [opened] |
| the life of a cached prefix | five minutes without a hit for helpers, forks and workflow agents; an hour for a main conversation; each hit resets it | [platform page] lines 265 to 281. Our own count: 296 helper cache lapses cost 46.2 M tokens (`harness-kit/ORCHESTRATION.md` section 7) [opened] |
| workers at once | 16 workflow agents by default, settable from 1 to 256; a warning above 25 agents or 1.5 M projected tokens. The app refuses the 21st helper | [platform page] the workflows page, lines 365, 455; not exercised. The refusal: [library t8-0109, by the board] |
| the fixed load of one helper before any work | 56,000 to 59,000 tokens | measured here [library hc1-0104]. For the leanest worker the platform allows: not measured |
| the machine | four heavy runs at once ran at 3.67 of a perfect 4 | measured by kit v1 on this PC (`harness-kit-v2/ARCHITECTURE.md` section 12) [opened] |
| the share of first answers that pass (q), per kind of place and model; the fault share of work that passes (e0) | not known | paired attempts on real places |
| what each look misses (m), and how alike two looks or two attempts fail | not known | planted faults counted per look; the joint table of several attempts at one place |
| the time of one request for one place; its spread | not known | timed single requests |
| s and the depth for real jobs; the share of places that send a need back | not known | counted on real jobs run through the scan and the template |

Two rows correct the stage before, which wrote that the first "decides the size of five of the ten groups" and is
not known, and that the second is assumed. Both are in this repository's files; neither is a settled fact.

---

## 4. The design in twelve sentences

1. Before a job, programs hold a map of the code and a licence for every place in it: its exact text, the signatures
   around it, the tests that reach it. No model reads anything for this.
2. A job starts with a wide, cheap scan: one small request per candidate place, all at once, on the cheapest model,
   answering in a fixed form whether the place is touched, and how.
3. One head, on the strongest model, then writes the template: everything that more than one place must agree on
   (names, signatures, shapes, conventions, the order of true dependence) and nothing else. A program checks it by
   building it as stubs.
4. Every place is then written by one request that has no tools and holds nothing. It reads a prefix that was paid
   for once (the fixed form, the conventions, the template, its area's list), its own place last, and returns a
   change, or the words "cannot from this: I need X".
5. All places of a generation are written at once against one fixed snapshot. Nobody reads anybody's change, and the
   template is closed while they run.
6. Each change meets a counted row of independent looks: programs first, then the tests that reach the place, then a
   model that sees the change and the request and nothing of the writer. A change that fails is thrown away and made
   again, twice at most. It is never mended where it was made.
7. Where a kind of place passes rarely, several different attempts are made at once, their number from the measured
   pass share. Passing losers are kept as spares.
8. A place whose worker is late gets a second start by itself. When a limit is reached no new area is opened, and
   second starts still fire inside areas at work.
9. The accepted changes are put together by a program in any order. The whole check is the only join. A fault there
   is traced to its place by splitting, a spare is swapped in, and only then is anything written again.
10. What a worker could not do comes back as a need. A need for text opens more of the code to that place and it runs
    again. A need for the template waits for the round's end and makes the next generation, in which only the places
    it touches run again.
11. One program outside every session starts and stops all of it. It sets the pace at whichever limit is active (the
    plan's meter, the machine's check slots, the one head) and gives things up in a fixed order.
12. Before the writing starts the job's floors are computed. The hand-back is printed from the kept facts against
    them, and the person's files change once, at the end, after the whole check has passed on exactly that result.

---

## 5. Architectures of different kinds, side by side

| | architecture | strong at | falls on |
|---|---|---|---|
| A | one long session with tools (as shipped by the vendor) | coherence: one head holds everything; needs no cut | the sum of a growing window (count); one line of requests (time); it checks its own work (quality) |
| B | a lead and helper sessions, one per file or task, merged at the end (kit v1's world; most agent systems) | uses what exists | measured on sessions by others: "wall-clock runtime is not substantially reduced despite parallel execution ... integration remains sequential and test-gated" (CAID, line 461) [opened]; agents that keep locks: "Twenty agents would slow down to the effective throughput of two or three" (a builder's report, line 61) [opened] |
| C | shared decisions first, planners by levels, a short session per place started from a loaded prefix, landing in batches on a moving line, three gates (the shipped design) | the reversal: state on the work; safety at the hand-back | the worker is still a session with tools and several requests; the line moves under the workers, so reads have to be registered and readers told; no count of looks, no sizes, one measure of seven |
| D | **this design**: one request per place with no tools; the template first; closed generations on a fixed snapshot; counted looks; variants from the pass share; assembly without order; floors per job; pace at the active limit | count, cost, time and quality move together on their dominant terms (section 10) | everything hangs on how often one request writes a place right; coherence rests on the template being complete (section 14) |
| E | whole-job attempts raced, the best chosen by the checks | the chance of one good result | as slow as one attempt, many times the tokens; kept inside the chosen one only per place and for the template |
| F | the whole change written by one request that reads the whole codebase | no borders at all | writes in series at one model's speed; the whole codebase fresh on the strongest model; ends at the window. Kept inside the chosen one as the case of a small job (D119) |

The fourth is chosen. The fifth and sixth live inside it as its two limiting cases. The first stays for the jobs
D124 names. What of the third is kept is in section 12.

---

## 6. The graph of decisions, and the decisions

Fifteen decisions. An arrow reads "rests on".

- D110 the aim: one objective under limits, floors first, the active limit decides what is given up.
- D111 the unit: one request, no tools, nothing held -> D110.
- D112 what is paid once: a tree of prefixes, one list per area -> D111.
- D113 independence made first: a program cuts, one head writes the template, generations are closed -> D111, D112.
- D114 finding the work: every place licensed beforehand, a wide cheap scan -> D111, D112, D113.
- D115 a reserve that fires by itself; under stress no new areas -> D114, D120.
- D116 accuracy: a counted row of independent looks, each tested, a reset, two tries -> D111, D113.
- D117 variants where the pass share is low; spares -> D111, D116.
- D118 assembly without order; the whole check the only join -> D113, D116, D117.
- D119 the loop finishes, not the worker; the size of a piece is measured -> D111, D112, D116.
- D120 control: one program, the pace at the active limit, a set-back, equal treatment by shape -> D110, D115.
- D121 the kept facts are sufficient, finest at the borders; the account is printed from them -> D111, D113.
- D122 a target per job before the writing; a cascade of model strength -> D110, D112, D114.
- D123 the order of proof and what ends the design -> all.
- D124 where the design does not apply, and what is done there -> D111, D113, D116.

In every block, **Why.** gives the mechanism with its place, the condition it holds under, its size in its own
field, its size in the kit as a derivation, and the numbers that are missing with the measurement that gives each.

### D110. The aim: one objective under limits; floors first; the active limit decides what is given up

**Depends on.** His words of 2 December ("speed, throughput, and cost"); the seven measures; cause 7 of the
diagnosis (one measure of seven).

**Alternatives.** (a) Speed first, tokens reported and not judged (the shipped design). (b) One weighted sum of the
seven, the weights asked of him. (c) A fixed target for every measure, all held at all times. (d) Least elapsed time
per job, inside limits that are constraints, with a fixed order of what is given up, switched by which limit is
active; a floor per measure computed for each job and reported against.

**Ruled out.** (a) by his words and by the shipped document's own sentence that across jobs throughput "is bounded by
the plan's token windows" [record]: cost is throughput. (b) asks him a design question, and the rate between a
second and a token is not one number: while the window is slack a token has no price, at the line it has one (a
limit that does not bind has price zero; the stage before opened that place) [account]. (c) cannot be held: the
control course's list exists because not everything can.

**Choice.** (d). Never given up: the person's files stay untouched until the whole check has passed on exactly that
result; the plan's window line; one writer per text. Given up only on his word: the quality target, which is "no
more faults at the hand-back than the vendor's session leaves on the same jobs", so it is measured, not asked for.
Given up when a limit is reached: the time target. Given up first of all: optional spending, in this order: excess
attempts (D117), second starts (D115), the full first wave in favour of a small one (D120). Three regions: tokens
slack (spend the optional things for time); the meter active (they go, in order); the check slots active (the pace
is set at the check).

**Why.** Mechanism: plant-wide control. Constraints are kept in a priority list, from limits that "can never be
violated" through those that "may sometimes be given up" down to the "desired throughput (give up when reach
bottleneck)"; a handle that is likely to saturate is paired with a target that may be given up (the control course,
part 5, lines 353 to 368) [opened]. Condition: the active limits can be told while running. Size there: none is
carried; the course's cases are its own. In the kit [mine]: "speed and cost at once" is then not a compromise
weight. It is two regions with a switch, and inside each region the dominant terms of count, cost and time fall
together (section 10). Missing: how late the meter's reading is and whether a program can read it (D120).

**Rests on.** record: `research-tree/build/KIT-REDO-STATE.md` ; record: `docs/program/KIT-V2-DIAGNOSIS-2026-12-07.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/c3-thailand19-course5/text.squeezed.txt` ;
assumption: the quality of the vendor's session on the same jobs can be measured well enough to serve as the target.

**Refuted if.** The active limit cannot be told from the readings a program has, or the regions switch so often on
late readings that the order of giving up does more harm than a fixed setting.

### D111. The unit: one request, no tools, nothing held

**Depends on.** D110; the one reversal the shipped design made (the state of the work is kept on the work).

**Alternatives.** (a) One long session with tools. (b) A session per file or task under a lead. (c) A short session
per place that proposes, answers its check and ends (shipped). (d) One request per place, without tools, that
returns an edit a program applies, or "I need text X", or "the template is wrong or silent here". (e) One request
for the whole job.

**Ruled out.** (a), (b): the sum of a growing window [library t1-0108], and no gain in time while joining stays one
at a time (CAID, line 461) [opened]. (c): several requests, each re-reading its window; a failed try is mended in
the window that made it; with tools its reads are not all seen [account: the code-structure audit, finding 1].
(e): right for a job whose whole reach fits one request; beyond that it writes in series and ends at the window
(kept as the small case of D119).

**Choice.** (d). The worker is given the prefix (D112), its place's exact text last, and a fixed form for its answer.
It runs no check and ends with its answer. What this establishes and what it does not: a worker without tools reads
only its request, so no place reads what another is writing, and no two write one text. Whether the changes agree in
behaviour is not established by this. That is the whole check's work (D118).

**Why.** Mechanism 1: no talk between running pieces gives output linear in their number: "there is no direct
communication between the processes running in parallel, which is key to perfect scaling behaviour without bounds",
linear at 18,000, 30,000 and 160,000 processors; a master process or direct communication "results in sub-linear
scaling behaviour" (the billion-task screen, lines 18, 41) [opened]. Mechanism 2: many small single instances beat
one with many threads: no module gained 10-fold from 16 threads, so "it is thus more beneficial to start multiple
instances" (map-reduce, line 52) [opened]. Mechanism 3: work side by side gives the sequential result only if every
read is a request a program sees; a missing input "is returned" as null and the function runs again (the build
engine, lines 47 to 51) [opened]. Condition: every input of a piece is fixed before it starts. Size there: linear to
160,000 processors, their case. Size here, arithmetic [mine]: a session of n requests pays the sum of its n windows;
one-request workers pay, per place, prefix + place + answer once. Missing: the pass share of one request against a
short session, per kind of place and model; the fixed load per request of the leanest worker (a default helper's is
56,000 to 59,000 tokens [library hc1-0104]).

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/virtualflow-2020/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/halvade-2015/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/C/t3-skyframe/skyframe-content.txt` ;
assumption: a place can be written right from text a program prepared often enough to pay; not measured.

**Refuted if.** On the same real places a one-request worker's charge per landed place, all tries counted, is not
below a short session's; or more than about half the places still answer "I need" after one widening.

### D112. What is paid once: a tree of prefixes, one list per area

**Depends on.** D111; what a token weighs on the meter; the platform's pages on the cache.

**Alternatives.** (a) Each worker handed its own tailored text, fresh. (b) One prefix for the whole job. (c) A tree:
the fixed form, the conventions and the template at the root; below it one list per area, cut out by a program (the
exact signatures of what the area's places use and of what uses them); the place last. (d) A site read once by a
loader session for every area the map names, kept alive by a clock (shipped).

**Ruled out.** (a): every token fresh at every worker, where a cached one weighed about a hundredth [library
r57-0175]. (b): too large on a big codebase. (d): a prefix a model has read lapses after five minutes without a hit;
excess is free only for what programs prepare.

**Choice.** (c). Every request runs from the most shared text to the least. The first worker of an area writes its
list to the cache; the others are held until its answer has begun. No list is written for an area with nothing to
fire. Lists hold exact text, never a model's prose about code. "I need X" puts X into that place's own tail and the
place runs again; it does not change the list.

**Why.** Mechanism: the tree code. "Neighboring bodies have similar interaction lists"; one scan keeps one list per
cell; such lists "must be somewhat longer for a given accuracy"; the code is "about a factor of two faster ... at a
fixed level of accuracy" (the guide, lines 51 to 85) [opened]. A far group counts as one body when the angle it
subtends is under a set value, which turns the square of the number of bodies into that number times its logarithm
(a course note) [opened]. Condition there: far influence is small, smooth and adds up, so an unopened cell's error
is bounded. In code one far line can matter wholly (the problem's). So the rule has no bound beforehand: its misses
are counted (each "I need") and repaired by running again. Size there: about 2, their case. Size here [mine]: the
list is paid about once per area and round; each further worker reads it at about 1 % (0.1 to 3.3 %; one week of
readings). The trade is the tree code's own: a shared list is longer than any one place needs, which raises the
count and lowers the charge. Platform: a fork's first message read 128,000 to 142,000 tokens from the cache (seen
once); for workflow agents the page speaks of the tools-and-system prefix. Not known: whether a list at the start of
their first message is read from the cache; to be tried (section 11).

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/tree/barnes-hut/barnes-treecode-guide/text-treeguide.txt` ;
record: `research-tree/build/ROUTER.md` ; record: `research-tree/build/units/kit-speed/MEASUREMENTS.md` ;
assumption: places of one area need nearly the same surroundings.

**Refuted if.** In every worker form the platform offers, the usage fields show the list written, not read, at the
workers' first requests; or tails outgrow lists because needs stay frequent.

### D113. Independence is made first: a program cuts, one head writes the template, generations are closed

**Depends on.** D111, D112; his word of 9 December on the structure of code (section 15 says what was read).

**Alternatives.** (a) A planner names all boxes and borders by levels (shipped). (b) No plan: workers settle shared
things by messages or locks. (c) Writes checked against the versions read, in one shared workspace. (d) A program
cuts the code into places by a fixed rule; one head writes one piece holding everything that more than one place
must agree on; each place gets the entries that bear on it as fixed text; the template cannot change while a round
runs.

**Ruled out.** (b): "about 1/3 of messages are never read, and only 21-23% are read before the recipient's first
edit"; "61% of runs with a concrete agreement still produce a merge conflict" (ParallACT, lines 334, 2790) [opened].
(c): gains at four writers and fades at eight: "once the manager can no longer partition the repository into
disjoint units, additional engineers create contention faster than useful parallel work" (STORM, line 569) [opened].
(a): kept only as the form the template takes when a job is too large for one head (the top entries first, then one
head per part with the top as fixed text).

**Choice.** (d). An edit may change no name, signature or exported shape that the template does not list: a program
checks that on the edit itself, and an edit that does it comes back as "the template is silent here". A needed
change to the template waits for the round's end; all such needs are settled together by the one head; that makes
the next generation, in which only the places the change touches run again. A place that a need names and that asks
for no new shared decision is served by the program at once. Only "B needs what A writes" orders places into levels.
A shared list (a registry, an index of exports) is written by no place: each returns its entry and a program
combines them. Before a round a program checks the template: every name resolves, and the new signatures build as
stubs against their users.

**Why.** Mechanism 1: the balanced-regions pipeline. What spans regions is taken out and resolved together "before
the individual reads in the pair are merged by coordinates into the appropriate subregional BAMs" (line 71); each
region carries 3 kilobases of its neighbour (line 62); regions are of equal size, twice as many as processors (lines
44, 62); "nearly all inter-process dependencies in the workflow have been removed, including elimination of two
major merge points" (line 38) [opened]. Size there: processors in use 92 % against 46 % and 30 % for two pipelines
that keep their merge steps; more than 13-fold from 8 to 192 processors where the others stop at 3-fold (lines 15,
18) [opened]. Mechanism 2: a large change is split into shards "tested, reviewed, and submitted independently" (the
large-scale-change chapter, line 200) [opened]. Mechanism 3, on model sessions: every remedy measured to work acts
before the write: an owner for the contested code (conflicts 67 % to 18 % of runs, passes 61 % against 29 %:
ParallACT, lines 334, 2791); about 130 tokens describing the neighbour's finished change (failures that show only
when two patches meet: 2.50 to 0.04; it "assumes a complete and accurate description": line 161 of that paper);
coupled files packed "into a single assignment" (STORM, line 570) [opened]. The structure-of-code field, as far as
read: a program can list what "might be affected" by a change (a forward slice over a dependence graph: the
reachability paper, lines 563 to 566) [opened]; the smallest such set cannot be computed (the slicing survey, line
369) [opened]; a set that misses an affected element is useless and one that over-reports costs sharpness (the
impact lecture, lines 50 to 52) [opened]; a found place that needs no new shared decision is the program's to add,
and only a changed shared decision goes to the one head [account: the audit of that field, finding 2]. Condition:
what spans can be named before the pieces run. Size here [mine]: speed against one line of the same work is
1/(s + (1 - s)/p); under this cut s is the scan, the template, one whole check and the hand-back over the job; the
generations multiply the writing only. An over-report enlarges the scan, not the template: the users of a changed
name are places of their own, listed by the map. Missing: s; the number of generations; the share of places that
send the template back.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/churchill-2015/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/parallact/2611.00314.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/C-codestruct/C9-reps-graph-reachability/program-analysis-graph-umich.txt` ;
record: `research-tree/build/units/kit-speed/arch/audit/AUDIT-C.md` ; assumption: most of what places of one change
must agree on is names and shapes that one head can fix first. Practitioners name the failure where it is not done:
workers' actions "based on conflicting assumptions not prescribed upfront" (line 66 of that report) [opened].

**Refuted if.** On real jobs more than about a third of places send the template back in the first generation, or
generations do not settle within three; or the whole check fails on most jobs for faults that belong to two places.

### D114. Finding the work: every place licensed beforehand; a wide cheap scan

**Depends on.** D111, D112, D113.

**Alternatives.** (a) The session explores by search and reading. (b) A ranked, bounded part of the map shown to
the planner (shipped). (c) A trained ranker of files. (d) A licence per place made by a program before the job;
candidates from the map, over-reported; one small request per candidate on the cheapest model; the answers to the
one head.

**Ruled out.** (a): a line of turns on the dearest model, its reads fresh. (c): no trained part, kept from the
shipped design. (b): kept as the scan's input; alone it lets the first stage drop what the second cannot bring back
[bank P35].

**Choice.** (d). Per content version a program makes, for every place: its exact text, the signatures of what it
uses and of what uses it, the tests that reach it, a key made from that content. For a job the candidates are the
map's answer to the request's words, grown along who-uses-what edges and along the repository's history of joint
change, over-reporting. Each gets one request in a fixed form: touched? how? what else? The bodies of those that
answer yes go to the one head (D113). A place named later is already licensed and simply fires.

**Why.** Mechanism 1: starts prepared in excess, a minority used: "About 100,000 potential replication origins form
... only 20-30% of them are active"; the loading machinery is "loaded in excess ... to provide this flexibility";
with part of the excess removed, copying is normal and stress is not survived ("hypersensitivity ... due to the lack
of dormant origins") (the review, lines 22 to 23, 259 to 260; squeezed text 237 to 242) [opened]. Condition: an
unused prepared start costs nothing more. Here that holds for what programs prepare and not for what a model reads:
so licences in excess and no lists in excess (D112). Mechanism 2, the structure of code: the starting set needs
understanding and the growing of it is mechanical [account: the field's earlier file, A12]; adequacy first (D113);
history shows coupling no analysis sees, at weak precision (one tool: a right place among its top three in 70 % of
queries, recall 33 %) [account: the audit, finding 6]. Size there: three to five prepared per one used. Size here
[mine]: licences cost no tokens; the scan costs its candidates times one small request on the cheapest model, in one
request-time. Missing: the scan's miss share (needs that name a place the scan saw and dropped); candidates per job.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/genetics/courtot2018-dormant-origins/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/C/t4-impact-lecture/lecture4.txt` ;
record: `research-tree/build/units/kit-speed/arch/LANE-C.md` ; assumption: a small request on the cheapest model can
tell "touched" from "not touched" well enough when it is told to over-report.

**Refuted if.** The scan drops places the job needed on most jobs and needs do not bring them back within one
generation; or the scan's fresh tokens exceed what one strong session spends exploring the same jobs.

### D115. A reserve that fires by itself; under a limit no new areas

**Depends on.** D114, D120.

**Alternatives.** (a) No second starts. (b) Idle slots spent by a priority order (shipped). (c) Every fired place
has a lap; if its worker has not answered within it, a second start fires by itself and the first to pass is kept.

**Ruled out.** (a): a round ends when its slowest place does. (b): it spends on what is idle, not on what is slow,
and needs a decision each time.

**Choice.** (c). The lap is a multiple of the measured time of that kind of place. When a limit is active no new
area is opened, and second starts still fire inside areas at work. A stretch with no possible second start (the one
head; a chain) is named as the job's fragile part.

**Why.** Mechanism: "Dormant origins have a precise lap of time to fire before being passively replicated then
inactivated by forks from adjacent origins. When fork progression is impeded ... they have an increased probability
to fire"; a model reproduces the levels seen in cells by this rule alone; "the density of origin firing depends on
fork speed", "at the level of individual clusters", "within half an hour" (squeezed text 251 to 268, 298 to 304)
[opened]. Under stress new clusters are held back "while allowing dormant origins to fire within those already
activated" (lines 316 to 319; read by nobody before) [opened]. Where there is no reserve the work breaks: "a paucity
of replication origins" in long genes (lines 280 to 286) [opened]. One system of parallel model calls names the same
loss: "the straggler effect among the parallel tasks when they need to join together" [account: the audit, finding
3]. Condition there: a spare start is cleared at no cost. Here it costs one request's answer, so it is optional
spending (D110). Size there: 20 to 30 % used. Size here: the share of places whose first worker passes the lap, a
tail share; no figure before the spread of request times is measured.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/genetics/courtot2018-dormant-origins/text.squeezed.txt` ;
assumption: request times of one kind of place have a tail worth cutting.

**Refuted if.** The slowest requests of a kind stay within about twice the median, so second starts never fire; or
second starts fail as the first did.

### D116. Accuracy: a counted row of independent looks, each tested, with a reset and two tries

**Depends on.** D111, D113.

**Alternatives.** (a) The writer checks its own work. (b) Cheap checks in order and three gates; a reviewer is never
a gate (shipped). (c) A vote of several writers. (d) The number of looks computed from the job's size and each
look's measured miss share; looks made independent pair by pair; each tested with planted faults; a failed change
thrown away, never mended; two tries.

**Ruled out.** (a): in this repository's build all 7 units later contradicted had passed their worker's own tests,
and checks from outside found them [library t7-0101, t7-0103]. (b): no count, and no way for a model's look to earn
standing. (c): copies of one design fail alike [bank P45].

**Choice.** (d). Per place the fault share must be at most the allowed share of faulty jobs over the number of
places. Looks, cheapest first: programs at the place (it parses; it builds or types; every name it uses exists in
the map, which is the look that catches made-up names; it changes nothing the template does not list); the tests
that reach the place; one model that sees the request, the template and the change and nothing of the writer, on
another model where there is one, asked for kinds of fault the first two do not test; then the whole check and one
look at the whole change (D118). Looks are bought until the product of their miss shares meets the target, and no
further. A look counts only with a measured miss share: faults of its kinds are planted at two to five times the
rate of real ones, and a look that has caught none in this job counts as absent. A kind of fault seen once goes into
every later look and into the planted set. A change that fails is discarded whole and the place is made again from
its licence with the failing output in its tail, once; after a second failure it goes to a stronger model or to D117.

**Why.** Mechanism 1: a second, driven chance to reject multiplies the error: binding alone gives about 10^-2 against
an observed 10^-4 (the course text, lines 152 to 165); "an error rate as low as" exp(-2D) against exp(-D), with D the
difference between right and wrong (the proofreading paper, lines 261 to 267); but where the driven step outruns
the first discrimination "we do not obtain any improvement" (squeezed text 279 to 281) [opened]. Mechanism 2: a
layer of protection is "independent of the initiating event or the action of any other layer", and its
"effectiveness and independence ... must be auditable" (lines 3494 to 3497) [opened]. Mechanism 3: a layer is worth
what its testing makes it: failure on demand is about failure rate times test interval over 2; tests "at least 2 and
preferably" 5 times the demand frequency; frequent demands "effectively proof-test the function" (lines 93 to 116)
[opened]. Mechanism 4: few tries select: "Any mechanism that limits the total number of encounters ... will favour
higher affinity clones because they have a higher chance of binding successfully in an early attempt" (a model;
squeezed text 431 to 440) [opened]. Mechanism 5: what 90 % of single reviews catch is written into all later reviews
(the hypothesis system, lines 996 to 1001) [opened]. Condition: independent chances to reject, with a reset between.
Here a one-request worker has no window to mend in, so every try is fresh by construction. The limit, from the
code-structure field: behind a model's work only a checker that is not a model is sound [account: the audit, finding
7]; a model's look is counted at its measured share and no higher. Size there: two orders per added look in that
case. Size here, arithmetic (illustration): a job of 100 places with 5 % of jobs allowed a fault needs at most 5
faults in 10,000 places; from a raw share of 0.2, looks that each miss 1 in 10 need three, and looks that each miss
3 in 10 need five. Each look also throws out some right work, so the row is held at what the target needs. Missing:
the raw fault share and the pass share per kind and model; the miss share per look; how alike a model look and a
model writer err.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/genetics/arxiv-2111.01189-proofreading-energy-error/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/pslg-fuel-storage-lopa/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/icheme-xviii-23-pfd/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/genetics/arxiv-qbio-0611046-gc-selection/text.squeezed.txt` ;
assumption: a model's look misses clearly less than everything among faults no program tests.

**Refuted if.** Planted faults show model looks missing nearly all of what programs do not test; or faults found
after the hand-back do not fall as looks are added.

### D117. Variants where the pass share is low; passing losers kept as spares

**Depends on.** D111, D116.

**Alternatives.** (a) One attempt, then the loop. (b) Excess only on idle slots under three conditions; the first
that passes kept, the others stopped (shipped). (c) For a kind of place with pass share q, M attempts at once so
that 1 - (1 - q)^M reaches the wanted chance; made different on purpose; passing others kept. (d) Whole-job attempts
raced.

**Ruled out.** (a): each failed wave costs a wave of time. (d): as slow as one attempt at many times the tokens.
(b): width here is tokens, not slots (D120), and stopping the losers throws spares away.

**Choice.** (c), as optional spending (D110). M is 1 where the pass share is near 1, which should be most places.
Variants differ by model, by stated approach, by the examples in the tail. Among passers a fixed rule chooses (the
fewest lines changed), not a judging model. When the whole check fails at a place, the next passing variant is
swapped in by a program before anything is written. The template itself is made in variants where a signal can
choose (a failing case that must turn; the stub build): that is the treatment of a job whose target is found while
working.

**Why.** Mechanism 1: the law of waiting: with rate k, the first of M independent runs arrives at rate M k: "What
would normally take 30 years on a single CPU could be simulated in 10 days using 1000"; its limit is "a minimum time
that each simulation must complete"; and when the first run crosses, "we restart all of the simulations from that
intermediate state" (lines 256 to 282, 300 to 304) [opened]. Mechanism 2: new variants are added and winners never
written over (lines 987 to 989 of the hypothesis system) [opened]. Mechanism 3: winners get more offspring: help
received sets "the number of divisions that they will go through during their next" cycle, 1 to 6 (lines 158 to 163)
[opened]. Condition: variants that fail independently; a target that exists before them. Size there: M-fold on the
waiting, down to the transit time. Size here, arithmetic: a pass share of 0.6 becomes 0.94 with three independent
attempts; a round needs about 1 + ln(places)/ln(1/f) waves, f the share failing a wave, so variants buy whole waves;
the M-fold in time is not to be had, since a place's time is its writing. With M passers kept at each of n places a
program holds M to the power n whole results for n times M writes. Missing: the pass share per kind; how alike
variants fail (gains from numbers are capped by likeness [bank P61]).

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/foldingathome-genomeathome/text.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/ai-co-scientist/squeezed.txt` ;
assumption: attempts made different on purpose fail differently often enough to matter.

**Refuted if.** The joint table of several attempts per place shows them failing on the same faults; or M stays 1
everywhere (the part is then idle, not wrong).

### D118. Assembly without order; the whole check is the only join

**Depends on.** D113, D116, D117.

**Alternatives.** (a) A session merges at the end. (b) Landing one at a time through the tests. (c) Landing in
batches on a moving line, readers of a changed part told or stopped (shipped). (d) All accepted changes of a
generation applied by a program to one copy, in any order; the whole check once; a failure traced by splitting.

**Ruled out.** (a): "61% of runs with a concrete agreement still produce a merge conflict, and those runs pass at
only 19%" (ParallACT, line 2790) [opened]. (b): "integration remains sequential and test-gated, limiting end-to-end
acceleration" (CAID, line 461) [opened]. (c) is needed where the base moves under the workers; here every place of
a generation is written against one fixed snapshot, so there is nothing to tell and nobody to stop.

**Choice.** (d). The whole check runs in the machine's slots, the tests the change can reach first; what failed
before the job and what flickers is set aside by a run made during the scan. On a failure: split the set of places
to name the one at fault, swap in a spare, then remake. Where each place passes alone and the pair fails, the two
are made one place for the next generation. One model look reads the whole change for agreement between places. The
person's files are changed once, after the whole check has passed on exactly that result, and the earlier state is
kept.

**Why.** Mechanism 1: regions made independent need no merge step and give the same result at any width ("100%
reproducibility") (balanced regions, lines 38, 49) [opened]. Mechanism 2: changes that rarely interact are tested
together: "we can test more than one change at a time"; it rests on narrow scope and on changes being "correct more
often than not"; a change is "cattle", "rolled back or otherwise rejected at any given time with little cost" (the
chapter, lines 125 to 133, 272) [opened]. From the code-structure field: splitting names a piece only when one fails
alone; for the pair the answer is upstream, grouping dependent edits [account: the audit, small points]; among human
teams a third of merges that looked clean failed the build or the tests (399 merges, three projects) [account: the
audit, finding 1], so the whole check is never skipped. Condition: pieces whose reach does not meet. Here: for
writes by the cut, for reads by D111; for behaviour not at all, which is this check's work. An identical result at
any width cannot be had, since a model's answer differs from run to run (the platform's); what can be had is that
the same looks pass. Size there: 92 % use with the merges gone. Size here: the join is one whole check however many
places; its time is the codebase's own on this machine. Missing: the share of faults that belong to two places.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/C/t4-swegoogle/ch22.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/caid/2603.21489.txt` ;
assumption: faults that belong to two places are rare enough that finding them at the whole check costs less than
an order of landing.

**Refuted if.** The whole check fails on most generations for faults of two places.

### D119. The loop finishes, not the worker; the size of a piece is measured

**Depends on.** D111, D112, D116.

**Alternatives.** (a) A worker works until its check passes. (b) A computed number of passes back to the same
worker, then a specialist (shipped). (c) A worker answers once; a program sorts; fresh starts carry the loop; the
size of a piece comes from a measured order.

**Ruled out.** (a), (b): many tries wear selection away (D116), and a window that mends grows.

**Choice.** (c). With share f failing per wave the writers and the looks carry 1/(1 - f) times the places, and their
slots are sized for it. The number of places in remake at once is held fixed. Size of a piece: measure, per kind and
model, how the fault share per decision moves with the number of decisions asked in one request; if it rises,
smaller pieces; if flat, the overhead per request decides; if it falls, larger. The largest case is the whole job in
one request, right when the job's reach fits one request and its writing is short.

**Why.** Mechanism: a unit run where it is selective, a separator behind it, and a return of what did not react: one
in ten a pass reaches about 96 % overall [account: the earlier chemistry file]; the load is arithmetic. Piece size
has a best point: "Very few, large chunks will lead to a high per-task runtime but an unevenly balanced workload,
whereas many little files will result in a large task scheduling and tool initialization overhead"; with too few
pieces an efficiency of about 90 % "drops to ~70%" (map-reduce, lines 54, 82) [opened]. Condition: what comes back
is unchanged; here a discarded change leaves nothing, since the copy is the program's. Size here, arithmetic:
f = 0.3 loads the loop 1.43 times, 0.5 twice. The overhead per request is the prefix it re-reads. Missing: the order
itself; no text read gives it for a model.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/halvade-2015/text.txt` ;
assumption: a worker told it may answer "I need" does so, and does not guess.

**Refuted if.** Needs are rare while the program look catches made-up names often; or pieces must be smaller than a
place.

### D120. Control: one program; the pace at the active limit; a set-back from the window's line

**Depends on.** D110, D115.

**Alternatives.** (a) A model's turn decides each start. (b) A dispatcher program with an order for idle slots and
sizes recomputed from rates (shipped). (c) No centre: workers pull from a list. (d) One program outside every
session; starts pulled by the free room of the active limit; a set-back; a few values held constant; no watching of
single workers.

**Ruled out.** (a): a model's turn takes minutes and re-reads its window. (c): the absence of a centre relieves a
limit that does not bind here: one store served 5 to 6.5 starts a second (the workflow system, lines 685 to 687)
[opened], and this job needs far fewer.

**Choice.** (d). The limits are the plan's meter, the machine's check slots and the one head. The window's line is
hard and read late: the set point is the line less the reading's error less the largest rise between two readings
(this round saw 43 points in ten minutes). Workers are alike by construction (one form of request, one list per
area, places of like size), so the program watches totals per area. A small first wave, one place per template
entry before the full width, saves tokens and never time: it is used only when the meter is the active limit.

**Why.** Mechanism 1: a hierarchy of simple loops, not one optimising controller: "the cost of modeling and tuning
this controller", against a hierarchy that works "without much need for models" (lines 162 to 173) [opened].
Mechanism 2: "Identify the main bottleneck ... Set the production rate at this location" (lines 377 to 380)
[opened]. Mechanism 3: control by design: "flow rate of each channel is implicitly controlled by the shape design of
the manifolds ... without incorporating a large number of sensors and actuators" (lines 282 to 291) [opened].
Mechanism 4: everything made between a stage going bad and a check noticing is bad [bank P28]: a wrong template
entry spoils every place that uses it; the small first wave bounds that in tokens; with or without it a wrong entry
costs one more wave. Condition: steady running; a job starts and ends empty. Size here: the set-back from the
meter's own log; nothing else can be derived. Platform, read and not exercised: up to 16 workflow agents at once by
default, settable to 256.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/c3-skogestad-cce2004-complete-plants/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/frontiers-numbering-up/text.squeezed.txt` ;
record: `research-tree/build/KIT-REDO-STATE.md` ; assumption: a program can read the meter often enough.

**Refuted if.** The set-back needed for late readings eats the gain from width; or the platform refuses starts far
below what the meter would allow.

### D121. The kept facts are sufficient and finest at the borders; the account is printed from them

**Depends on.** D111, D113.

**Alternatives.** (a) State in sessions' windows, notes at a hand-over. (b) A ledger with claims, leases, registered
reads and entries written by workers (shipped). (c) Facts kept by the program per place and generation: the licence
and its key, the template generation, each attempt with its request's key and its looks' results, the accepted
change, spares, needs.

**Ruled out.** (a): reversed already by the shipped design. (b): an entry "written by a model is its own account and
can mislead" (its own words) [opened]; with one request per place nothing is ever half done, so the entry has no
job.

**Choice.** (c). What a later start does may depend on the kept facts only. The slow things of a job (a naming, a
convention, an approach taken) are written out in the template and the root of the prefix. Test: the same work by
one-request workers and by one long session; if faults per place fall as the worker gets longer, the template is too
coarse. Across jobs, by content key: licences, scan answers, attempts (the reuse is of an attempt, which still meets
the looks), kinds of fault seen, and the measured shares per kind of place that size the next job. The hand-back is
printed from these facts.

**Why.** Mechanism: many short runs combined through a table of step-to-step chances recover the long-run behaviour
"even if the short trajectories used to construct it were not initiated from equilibrium"; with too coarse a
division the slow time scales "are always underestimated"; merging states afterwards "will degrade the approximation
quality" (lines 84, 104, 117) [opened]. A structured shared model let many agents "run for eight times as many
iterations" (lines 85 to 92 of that system) [opened]. Condition: given the state, what follows does not depend on
the path. Here a one-request writer has no path; the condition has to be shown for the one head. Size: none can be
derived; the test has a predicted direction (the slow things are lost first).

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/msm-chodera-noe-2014/squeezed.txt` ;
record: `harness-kit-v2/ARCHITECTURE.md` ; assumption: conventions can be written out well enough to be followed
from text.

**Refuted if.** One long session makes clearly fewer faults per place than one-request workers on the same places
with the same looks, and a fuller template does not close the gap.

### D122. A target per job before the writing; a cascade of model strength

**Depends on.** D110, D112, D114.

**Alternatives.** (a) No target; tokens reported afterwards (shipped). (b) Each run compared with the last. (c)
Floors computed after the cut: least fresh text; least strong-model text, by a cascade from the strongest model
down; least time.

**Ruled out.** (a): efficiency has no denominator that belongs to the job. (b): measures habit.

**Choice.** (c). No token of a stronger model goes to a place a weaker one passes, per kind, from measured pass
shares. Where the window's supply of the strong model runs out is the job's pinch. Floors are recomputed per
generation, and work found later is shown as outside the first target.

**Why.** Mechanism: the problem table. Pass each interval's surplus downward and add the largest shortfall at the
top: "the minimum external heat supply to enable the network working is read as 1710 kW ... the minimum external
cooling is 280 kW ... there exists a point where the heat flow between the points is zero"; "the pinch point divides
the process into two separate systems" (lines 208 to 248, 273 to 283) [opened]. Condition: one amount on one scale
along which it moves one way, and every duty known before design. Here two such amounts: text already paid for, and
model strength (that a stronger model passes whatever a weaker one passes is assumed). Duties are known after the
scan and the template, so the target is set before the writing, not before the job. Size here [mine]: per fresh
token against Opus, Fable weighed 2.7 to 5.6 and Sonnet 0.15 to 0.51 (one week); a place moved from the strongest
model to the middle one is charged 5 to 37 times less if it still passes. A builder reports of a strong planner with
cheap workers: "Every mix produced similar quality, but the costs varied enormously" (line 54 of that report)
[opened]. Missing: pass shares per model and kind; what output weighs against input.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/c8-dtu-pinch-tech-1/text.squeezed.txt` ;
record: `research-tree/build/ROUTER.md` ; assumption: strength is one scale.

**Refuted if.** Places written by the weaker model fail their looks so often that the remakes cost more than the
stronger model would have.

### D123. The order of proof, and what ends the design

**Depends on.** D110 to D122.

**Alternatives.** (a) Build the pipeline, then compare. (b) The shipped order: the switch at one site, one site with
many places, planning, paired runs. (c) Platform facts first, by how much hangs on each; then the unit; then the
template; then paired jobs; each step with the result that ends the design or one part of it.

**Ruled out.** (a): the dearest way to learn that the unit does not pay.

**Choice.** (c), as listed in section 11. Nothing is tried without his word.

**Why.** A limit's price says what to try first (section 2); and no outer part is built over an inner one that has
not held, which is kept from the shipped design [opened].

**Rests on.** record: `harness-kit-v2/ARCHITECTURE.md` ; assumption: the steps can be run on copies of real
codebases without touching anyone's files.

**Refuted if.** A later step overturns what an earlier step was taken to show.

### D124. Where the design does not apply, and what is done there

**Depends on.** D111, D113, D116.

**Alternatives.** (a) Every job through the pipeline. (b) A gate with three lanes (shipped). (c) The same parts with
their limiting cases named.

**Ruled out.** (a): a job of a handful of places has nothing to balance (map-reduce, line 82) [opened]; where no
check exists there is no selection.

**Choice.** (c). A small job: one request, or one short session. A chain, where each step needs the body of the one
before: one hand. A job whose worth is judgment, or a codebase where no look can be brought: one long session, and
the hand-back says that nothing checked the result. A target found while working: the template in variants where a
signal chooses (D117), else one session. Practitioners' present finding is the caution here: such systems "work best
today when writes stay single-threaded" (line 82 of that report) [opened]. This design claims otherwise only where
the template can be written first, and D123 says what would show it wrong. The one long session that remains is
where his session tree applies; this design leaves that tree as it is.

**Why.** The fields' own limits: no run is faster than its transit; no check, no selection; what is not in the
state is lost.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/halvade-2015/text.txt` ;
assumption: the limiting cases can be told at the scan.

**Refuted if.** So many real jobs fall into the limiting cases that the pipeline is rarely used.

## 7. Consistency across the decisions

- One request with no tools (D111) is what lets the snapshot stay fixed (D113), the reads be known exactly (D118),
  every try be fresh (D116) and the reuse of an attempt be sound (D121). If D111 falls, those four lose their
  ground and the worker becomes the shipped design's short session.
- Everything optional (D115, D117, the full first wave) is switched by one rule (D110, D120). None of it is needed
  for a correct result.
- Two decisions pull two ways and each is settled by a law: a shared list raises the count and lowers the charge
  (D112; settled by what a cached token weighs); more looks raise accuracy and throw out right work (D116; the row
  is held at the target).
- Closure (D113) delays a change of the template by at most one round. A round is one request-time and its looks,
  which is short against the one head's own time.
- The stub build (D113) and the small first wave (D120) both guard the template: the first sees form, the second
  sees meaning through the first users' tests.
- No decision needs a platform fact known to be false. Three facts are read and not exercised, and one was seen
  once (section 11).

## 8. The system as a whole

**Stocks.** Licensed places; places at work; changes waiting for looks; accepted changes; spares; needs held for the
round's end; the window's remaining tokens; check slots.

**Flows.** Licence, fire, write, look, accept or discard, assemble, whole check, hand back.

**Loops, nested by speed.** (1) Remake: a discarded change, a fresh start (seconds to a minute). (2) A need for
text: widen and run again. (3) A second start by its lap, acting by itself. (4) The generation: needs for the
template, the head amends, the touched places run again (minutes; the slow loop, and the number of generations sets
the time). (5) The meter: a reading moves the width. (6) Across jobs: measured shares size the next job.

**Where work waits, by design.** Changes in front of the look and check slots; needs in front of the one head.
Nothing waits in front of a writer while the meter is slack.

**What sets the pace.** For a wide job the one head and the whole check (the serial share); under a full window the
meter; never the number of places.

**Regime.** Places are decoupled, each with its own way through the looks, so the limit is one stage's rate and not
the sum of all stoppages [bank P24]. A join waits for its slowest input [bank P65]: the lap is for that. The one
persistent source of faults is the template [bank P28]: it is guarded twice.

**Conservation.** Every accepted change has one licence and one template generation; a place is accepted once;
every token charged is of one of four kinds and is counted once.

## 9. The seven measures together

| measure | moved by | paid for in | read in a test as |
|---|---|---|---|
| time taken | D111, D113, D118 (width with no join in series); D115, D117 (the tail; fewer waves) | tokens, for D115 and D117 | elapsed time to a passing whole check, paired with the vendor's session |
| throughput | follows cost when the window is full and time when it is slack | | jobs per window |
| token count | D111 (no growing window) | D112 raises it: shared lists are longer | all four kinds, once per message |
| token cost | D112 (cached), D122 (the cascade), D114 (the scan on the cheapest model) | D116 and D117 spend it | fresh tokens weighed per model |
| efficiency | D122 | | each measure over its floor |
| quality | D116, D118, D113 | time and tokens for looks | faults per landed place; faults after the hand-back |
| hallucinations | D111 (no tools: only given text), D116 (the look that checks every name), D121 (the account printed from kept facts) | | names that do not exist, caught per look; statements in the hand-back with no kept fact behind them |

The rule that weighs them is D110: inside limits, least time; the order of giving up is fixed; the active limit
switches it.

## 10. What is expected, and how that is known

Nothing was measured. Each line is a law with its premises.

- **Count per landed place** [mine]: (1 + remakes) x [attempts x (prefix + place + answer) + looks], against a
  session's sum of windows. Illustration with assumed inputs: a helper's measured load of 58,000 tokens, a list of
  20,000, a place of 4,000, an answer of 2,000, 1.2 attempts, one model look, a quarter remade: about 240,000 tokens
  per place, most of it cached re-reads. With a lean worker of 10,000: about 100,000. So the count falls by a small
  factor, not by the 13 to 39 of the reading sessions, unless the fixed load per request is small. That load is
  among the first things to measure.
- **Cost per landed place** [mine]: fresh place + answer + the look's fresh part, each times its model's weight,
  plus about 1 % of what is re-read. In the same illustration: about 14,000 fresh-equivalent tokens times the
  writing model's weight. The charge is set by answers and fresh place text, not by prefixes. What the vendor's
  session charges per place on a coding job is not measured, so no ratio is given.
- **Time** [mine]: scan + head + generations x waves x (one request + its looks) + one whole check, with about
  1 + ln(places)/ln(1/f) waves. Bound: 1/(s + (1 - s)/p). Illustration: 100 places, a fifth failing per wave, 70
  seconds a wave, two minutes for the head, five for the whole check: about twelve minutes, against about two hours
  for one line of 300 requests; s is then about 0.06 and the bound about 17. The whole check's time belongs to the
  codebase.
- **Quality**: the product law of D116. No fault rate can be stated before the shares are measured.
- **In their own fields**: processors in use 92 % against 30 % with the merge steps gone; width linear to 160,000
  processors; two orders of accuracy per added look; 20 to 30 % of prepared starts used. These are the fields'
  cases. They are not carried as figures.

## 11. What is measured first, and what ends the design

Nothing below was tried. Each needs his word.

**Platform facts, in the order of how much hangs on each.**
1. Whether workers of one kind read a shared list from the cache at their first request, in each form (a fork; a
   workflow agent; a run started by a program). How: read the usage fields of the first requests.
2. The fixed load per request of the leanest worker (no tools).
3. What output weighs against input on the meter, and the five-hour meter: one known workload alone, the meter read
   before and after.
4. How many one-request workers start at once, and what refuses them.
5. Whether a program can read the meter, and how late the reading is.

**Then on real places and jobs, on copies.**
6. The unit: the pass share and the charge per landed place of one request against a short session, per kind and
   model; request times and their spread.
7. Needs per place after the scan and after one widening; the share that names the template.
8. Miss shares by planted faults, per look; the joint table of several attempts.
9. The template on real jobs: generations to settle; s.
10. Paired whole jobs against the vendor's session, each at least twice, also on codebases that are not his.

**What ends it.** After 1 and 2, no shared read, or a load that cannot be made small: D112 falls and the charge with
it. After 6, the unit does not pay: the worker becomes the shipped design's short session. After 7 and 9, most
places send the template back or generations do not settle within three: independence cannot be made first, and
what remains is one session with readers. After 8, model looks miss nearly everything programs do not test: only
codebases with strong tests qualify. After 9, s above a half on most jobs: at most twice as fast, which does not pay
for the parts. After 10, more faults after the hand-back than the vendor's session.

## 12. Set against what shipped

**Kept, because the law lands there.** The map made by a program and built to over-report; state on the work;
proposals applied by programs; the hand-back gate and its one step; a baseline run ahead; shared lists combined; one
operation applied at many places by a program; no trained part; the one-session case.

**Changed.** The worker: a short session with tools becomes one request without. Planning: planners that name every
border become a program that cuts and one head that writes only what spans. The base: a moving line with registered
reads and notices becomes a fixed snapshot per generation. Joining: batches through a second gate become any order
and one whole check. Retries: computed passes in the same worker become discard and two tries. Excess: idle slots
under three conditions become a number from the pass share, with spares kept. Second starts: a priority order
becomes a lap. Reviewers: never a gate becomes a look counted at its measured share. Sizes: from rates on the job
become laws with measured shares. The aim: speed first becomes one objective under limits.

**Gone.** The loader sessions and their clock; the landing line, its bound and its notices; the merger; the
specialist; claims and leases for workers (an answer from an old generation is refused by its tag).

**New.** The scan; the floors per job; planted faults; the count of the row; the order of giving up; the lap.

## 13. How this design was kept clear of each named mistake

The diagnosis' eight causes.
1. *What was read was not what he named.* The published, engineered systems are the main ground here (balanced
   regions, map-reduce, the billion-task screen, volunteer computing, many short runs), each opened by this session.
2. *The fields were asked a software question.* The frame is the job's floors, and the skeleton itself changed
   (section 12).
3. *Strength was filed as an assumption that fails.* Many, cheap, independent, a complete template and sizes are
   each a decision (D111 to D114, and the "Why" of every block).
4. *A transfer rule that passes only what fits.* Requirements on a made target; platform facts marked read, seen
   once, or not known.
5. *Nobody who designed had read.* About sixty places were opened by this session and are listed with their lines;
   what comes from an account is marked and never stands alone under a choice. In part only: section 15.
6. *No sizes.* Every block: the size there, the size here, what is missing.
7. *One measure of seven.* D110 and section 9.
8. *One pass, compiled into plain function words.* Each part names its mechanism. **Not avoided:** this is one
   session's one pass, of the same model as every session before it, and nobody has attacked it.

The round's own: a reader's model chosen by raw tokens (here the meter's weights are used, D122); gathering without
a ceiling (here reading went by decision). This session's own: its first write was refused by the form check over
three wordings; the five-hour limit stopped it once; its window did not hold the structure-of-code texts whole.

## 14. The weakest points

1. How often one request writes a place right is not known. Everything hangs on it.
2. The template's meaning has no sound check before work spreads. The stub build sees form; the first users' tests
   see part. Where the one head is silent, a place guesses.
3. Agreement between places that the template does not carry: many small silent decisions. The look at the whole
   change is a model's look.
4. The structure-of-code field was read in part (section 15). How large the over-report is, and how sure "changes
   nothing the template does not list" is on code without types, are not answered by what was read.
5. How alike looks and variants of one model family fail is not known.
6. The meter facts rest on one week; the cache facts on pages and one small run.
7. Codebases without tests: accuracy cannot be bought by programs there.
8. One head, one pass.

## 15. What was not read

- **The structure of code**, by his word of 9 December. Read by this session: the field's earlier file, section A
  whole (`research-tree/build/units/kit-speed/arch/LANE-C.md`); the audit of that field, section 3 whole; the
  slicing survey at lines 360 to 372, 849 to 872, 1353 to 1400 and 2894 to 2935 of about 2,900; the reachability
  paper at lines 555 to 600 and 1032 to 1058; the large-scale-change chapter, the build engine's page and the impact
  lecture at the places named. Not read: the rest of the slicing survey (its sections on pointers and on
  unstructured control flow among them), the longer reachability report, the dependence deck, the other texts of
  that field's folder end to end. Of the five questions the stage before set: the first is answered in outline (a
  program can list what might be affected, never the least set; what no analysis sees shows in history and in
  tests); the second and third are not answered in sizes; the fourth and fifth only from the earlier file. **D113
  and D114 stand on this partial reading. A reader with a fresh window should read that field whole and judge those
  two decisions again before anything is built on them.**
- About 150 texts that no session of the round read. Of them this session opened the second half of the spare-starts
  review (lines 294 to 320), a course note on tree codes, and the code-structure texts above.
- The two decision files behind the shipped design; the audits other than the code-structure one's section 3; the
  session tree's field files; blood-vessel branching, which has no account; the lecture on synthesis on a support,
  whose text did not search.
- No laboratory procedure was read for or written. The platform's safety check stopped nothing in this session.
