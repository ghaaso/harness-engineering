# Kit v3: the build plan (hand-over, 10 December 2026)

> **Not yet (10 December 2026).** Do not start from this page. The design is being completed first: what v3 left out
> is being made up (the reading on the structure of code, and material that was gathered and never used), and a
> final design follows. This page will be written again from that final design. Until then it describes the build of
> v3 as it was planned on 10 December, and part B below is being done on this side.

You are asked to build kit v3: a pipeline that takes one coding request and a codebase and hands back a checked
change, written by many small model requests at once instead of one long session. This page is the plan for that
build and the one place to start. The design it builds is
[harness-kit-v3/ARCHITECTURE.md](../../harness-kit-v3/ARCHITECTURE.md) (read its section 4 first: the whole design in
twelve sentences). This page does not repeat the design's reasons. It says what to build, in what order, when each
part is done, and what is still not known.

**Where things stand.** v3 is a design only. Nothing of it is built, run or tested, and every size in it is a
derivation from a law, not a result. Kit v1 exists (rules, hooks and five commands in Rust) and is reused below.
Everything named here is on the branch `bilal/build`.

**Done means:** one command runs a real job end to end on a copy of a codebase and prints a hand-back; the same jobs
have been run by Claude Code as shipped; and the numbers the design could not know (section 6) have been read from
those runs.

**What you need, all of it here or public.** This branch of the repository. A Rust toolchain (kit v1 is a Cargo
workspace). Your own Claude Code plan: the pipeline spends model tokens against it. The texts for the reading in part
B: every one public, listed with its address and a one-line fetch command in
[01-reading-sources.md](01-reading-sources.md). Nothing has to be asked of anyone.

**What is yours to decide**, without checking back: the branch you work on (your own, cut from `bilal/build`; `main`
takes pieces by pull request, as [OWNERS.json](../../OWNERS.json) says); where the code goes (suggested: new crates in
the `harness-kit/rust/` workspace, so they can use v1's crates directly); which programming languages the map handles
first; the codebases and jobs (part G says how to choose them); your budget; and whether either of the two parts in
section 8 gets an adversarial review. Where this page leaves something open it says so and gives a starting value.

## 1. How Bilal wants it built

His words of 9 December 2026, unedited. They outrank this page.

> Okay, I don't know whether the single request test or the two platform checks are worth it or not, but we need to
> clear these doubts and actually build a proper pipeline that could potentially give us extreme results. So yeah, plan
> towards working towards that. Understood. And I am forbidding you from starting unnecessary, meaningless adversarial
> reviews. We will only review something adversarially if that specific part of the pipeline or something will cause
> significant damage to us. Then we'll see about reviewing it, but no regular reviews and no running the whole pipeline
> after every small step. It would be much faster and better if we like built it all, then ran it, tested it, then
> progress backwards, etc., etc. Because so we, instead of wasting time, etc., etc., we could do this and uh, make up
> for where it's going wrong, and so that we can build the final proper pipeline that we could expect to give us
> extreme results.

What follows from them for this build:

1. **Build all of it first.** The whole pipeline runs for the first time when every part exists (section 5).
2. **Each part is checked by its own tests only**, written with the part. No run of the whole after a small step.
3. **No regular reviews.** An adversarial review is only for a specific part that could cause significant damage.
   The two parts that qualify are named in section 8.
4. **After the first whole run, work backwards** from the result to the first stage that goes wrong, and repair there
   (section 6).

## 2. The pipeline, and its words

| word | meaning |
|---|---|
| place | one piece of code that one request writes |
| licence | what a program prepares for a place before any job: its exact text, the signatures of what it uses and of what uses it, the tests that reach it, and a key made from that content |
| scan | one small request per candidate place, on the cheapest model, answering in a fixed form whether the place is touched and how |
| template | one text that holds everything more than one place must agree on (names, signatures, shapes, conventions, the order of true dependence) and nothing else |
| prefix | the shared text at the start of every request (the fixed form, the conventions, the template, the area's list), paid for once and then read from the cache |
| area, list | places that share the same surroundings, and the one list of exact signatures cut out for them by a program |
| generation | one round in which all places are written at once against one frozen copy, with the template closed |
| look | one independent check of a change: a program, the tests that reach the place, or a model that sees nothing of the writer |
| need | a worker's answer when it cannot write its place: "I need text X", or "the template is silent or wrong here" |
| spare | a change that passed its looks and was not chosen |
| lap | the time after which a late place gets a second start by itself |
| floor | the least any arrangement could spend on this job, computed before the writing |

The flow, in the design's own order: programs hold a map and a licence for every place. A job starts with the scan.
One head on the strongest model writes the template, and a program checks it by building it as stubs. Every place is
then written by one request that has no tools and holds nothing; it returns a change or a need. All places of a
generation are written at once. Each change meets a counted row of looks; a change that fails is thrown away and
made again, twice at most, never mended. Accepted changes are put together by a program in any order, and the whole
check is the only join. One program outside every session starts and stops all of it and sets the pace at whichever
limit is active. The person's files change once, at the end, after the whole check has passed on exactly that result.
The picture: [kit-redesign.png](../../harness-kit-v3/diagram/kit-redesign.png).

## 3. What exists already

Kit v1 is in [harness-kit/](../../harness-kit/README.md), Rust, under `harness-kit/rust/`. It holds sessions to routes
and limits; it does not run a job. The table is taken from the v2 document, which says of it "to be confirmed by
whoever built v1": check each row against the code in `harness-kit/rust/crates/` before leaning on it.

| v3 needs | v1 has |
|---|---|
| own copies of the code, and landing with an undo on a failing check | `kit-unit`: git worktrees, one landing at a time, undo on a failing check. Built and tested, never used on a real project |
| the whole check, several test files at once | `kit-check`: test files through a queue, slow files cut into shards. Measured on one machine |
| slots per kind of heavy command, with a timeout that ends the process tree | `kit-queue` |
| tokens counted per session, once per message | `kit-tokens` |

Not built, and needed: everything else on this page.

## 4. The build, in order

Two things start first, side by side. Then five parts that need only the shared forms, and four that wait for the
reading. Then the wiring.

| order | part | waits for |
|---|---|---|
| first | A. The shared forms | nothing |
| first, beside A | B. The owed reading of the code-structure material | nothing |
| then | C. The worker and its prefix · D. The looks · E. The control program · F. The kept facts, floors and hand-back · G. The jobs and the paired comparison | A |
| then | H. The map and licences · I. The scan · J. The cut, the template and the generations · K. The join | A and B |
| last | L. The wiring: one command | all |

Decision numbers (D110 to D124) are those of the design's section 6.

### A. The shared forms (first, by one builder)

The design's own first rule, applied to our build: what more than one part must agree on is written first and closed
while the parts are written. As code that builds: a request and its three answers (a change, "I need X", "the
template is silent or wrong here"); a licence; a template entry; the tag of a generation (an answer from an old
generation is refused by its tag); the kept facts per place and generation (D121); the counts of tokens in four
kinds (input, cache written, cache read, output), once per message.

Done when: every other part compiles against these forms as stubs, and the forms round-trip to disk.

### B. The owed reading (beside A)

The two decisions that carry the hardest step, how the work is cut into independent places (D113) and how the places
are found (D114), rest on a partial reading of the code-structure material. The design says so itself (its section
15) and Bilal called that reading essential on 9 December. One reader with a fresh window reads that material whole
and judges the two decisions again. This is reading by the one who decides, not a review.

Every text is public. [01-reading-sources.md](01-reading-sources.md) lists each with its address (all 24 answered on
10 December 2026), one command that fetches them all, and which lines the design session already read. Two files of
that field are in the repository and are read first: [LANE-C.md](../../research-tree/build/units/kit-speed/arch/LANE-C.md)
(section A: the field's principles) and [AUDIT-C.md](../../research-tree/build/units/kit-speed/arch/audit/AUDIT-C.md)
(section 3: what the field teaches that would change the design).

The reading has five questions to answer. They were set by the stage before the design
([TRANSFER.md](../../research-tree/build/units/kit-redo/TRANSFER.md), section 9):

1. Can a program, from the code alone, find every change that spans a border: for a place and a kind of change, the
   other places that must agree? How complete is it, and which links stay invisible (links made at run time, names
   built from strings, configuration)? An over-report is safe; a miss is not.
2. How large is the over-report? If what a program must count as "may be affected" is commonly a large share of the
   code, the template swallows the job and the cut gives little.
3. How sure is "this change stays inside its body" on typed code, and on code without types?
4. Along which edges is distance counted when more of the code is opened to a place (who calls, who reads what
   another writes, what changed together), and what does the reachability over them cost?
5. Which units cannot be cut at all (parts that depend on each other in a ring)? They are one place by nature.

No reading gives how often changes span borders on real jobs: that comes from the first whole run.

It must also settle one thing the design leaves open: **the rule by which a program cuts code into places.** The
design says "by a fixed rule" and that the size of a piece is to be measured (D119), and names no rule. Until the
reading settles it, keep the rule a setting of the map. A starting value, mine and not the design's: one top-level
definition per place, a file without definitions as one place.

Done when: an answer to each of the five questions exists with the lines it rests on, and with it a short amendment
to D113 and D114, or the words "they stand". The judgment is the reader's: no one else has to pass it.

### C. The worker and its prefix (D111, D112)

**Two facts about the platform come first, inside this part.** They take a handful of requests, and they decide which
form the worker is built in and whether a shared prefix can be paid once at all.

1. Do workers of one kind read a shared list from the cache at their first request? Try each form the platform offers
   (a fork; a workflow agent; a request a program starts): several workers with one list at the start of their first
   message; read the usage fields. If the list shows as written, not read, in every form, D112 falls: stop and say so.
2. The fixed load of the leanest request with no tools, in tokens. The design's own arithmetic says the token count
   falls only by a small factor unless this load is small (its section 10).

Then the worker: it is given the prefix, its own place last, and a fixed form for its answer. It has no tools, runs
no check, and ends with its answer; a program applies the edit to a copy. The first worker of an area writes the list
to the cache and the others are held until its answer has begun. "I need X" puts X into that place's own tail and the
place runs again; it does not change the list.

Done when: on a small codebase the three answers parse and an edit applies cleanly to the copy; the usage of every
request is kept in the four kinds; workers after the first show the list as read from the cache.

### D. The looks (D116, D119)

Cheapest first. Programs at the place: it parses; it builds or types; every name it uses exists in the map (this is
the look that catches made-up names); it changes no name, signature or exported shape the template does not list.
Then the tests that reach the place, from its licence. Then one model that sees the request, the template and the
change and nothing of the writer, on another model where there is one. Faults are planted at two to five times the
rate of real ones; a look that has caught none in a job counts as absent; a kind of fault seen once goes into every
later look. A change that fails is discarded whole and the place is made again from its licence with the failing
output in its tail, once; after a second failure it goes to a stronger model or to variants. The number of looks is
computed: they are bought until the product of their miss shares meets the job's target, and no further.

Done when: on changes with planted faults each look's catches are counted and kept; a change that renames something
the template does not list comes back as "the template is silent here"; a made-up name is caught by the name look; a
discarded change leaves nothing in the copy.

### E. The control program (D110, D115, D117, D120)

One program outside every session starts and stops everything. The limits are the plan's usage meter, the machine's
check slots (`kit-queue`) and the one head. The set point is the meter's line, less the reading's error, less the
largest rise seen between two readings. A late place gets a second start after its lap, and the first to pass is
kept. When a limit is active no new area is opened; second starts still fire inside areas at work. Optional spending
is given up in a fixed order: excess attempts, then second starts, then the full first wave in favour of a small one.
Variants: for a kind of place with pass share q, M attempts at once so that 1 - (1 - q)^M reaches the wanted chance;
M is 1 until a share is measured; among passers the fewest lines changed wins. Never given up: the person's files
stay untouched until the whole check has passed; the meter's line; one writer per text.

Done when, with a stand-in meter and timed stand-in workers: it never starts past the line; a second start fires
after the lap; no area opens under a limit; things are given up in the fixed order; after a kill it carries on from
the kept facts alone. Found while building: whether a program can read the meter and how late the reading is; how
many one-request workers start at once and what refuses them.

### F. The kept facts, the floors and the hand-back (D121, D122)

Kept by the program per place and generation: the licence and its key, the template generation, each attempt with
its request's key and its looks' results, the accepted change, spares, needs. What a later start does may depend on
these facts only. Floors are computed per job once the scan and the template are done: the least fresh text, the
least strong-model text (no token of a stronger model goes to a place a weaker one passes), the least time. The
hand-back is printed from the kept facts against the floors. The person's files change once, after the whole check
has passed on exactly that result, and the earlier state is kept (`kit-unit`).

Done when: every line of a printed hand-back traces to a kept fact, and a line without one is refused; the step that
writes the person's files refuses a result other than the one the whole check passed; its undo restores the earlier
state.

### G. The jobs and the paired comparison

A set of real jobs on copies of codebases, each with a request, a fixed base and a check that decides pass. The same
jobs run by Claude Code as shipped, each at least twice, recorded in the same form: tokens in four kinds, elapsed
time, faults found after the hand-back. And the read-out that walks a finished job back from the hand-back to the
scan (section 6).

You choose the codebases and the jobs; nothing has to be supplied. What the choice must meet: every codebase has
tests that run (the design sends a codebase without tests to one long session, D124); at least two codebases, by
different teams and of different sizes, since the kit has to hold on code it was not shaped on; jobs of different
widths, from a handful of places to many. Open-source codebases are fine. A way to make a job without writing one (a
suggestion of this page, not the design's): take a past change from the codebase's own history. The base is the
commit before it, the request is its issue or its description, and the check is the tests that change added or
altered, together with the suite that passed before it.

Done when: a job replays from its base on a fresh copy, and one shipped-session run of it is on file.

### H. The map and licences (D114; after B)

A program, per content version, makes a licence for every place. No model reads anything for this. For a job the
candidates are the map's answer to the request's words, grown along who-uses-what edges and along the repository's
history of joint change, built to over-report. The design names no programming language; the jobs of part G decide
the first ones.

Done when: licences equal a brute-force recount on a small codebase; a changed file changes only its own places'
keys; "the tests that reach it" agrees with a coverage run on a sample.

### I. The scan (D114; after B)

One small request per candidate, all at once, on the cheapest model, in a fixed form: touched? how? what else? The
bodies of those that answer yes go to the one head. A place named later is already licensed and simply fires.

Done when: the answers parse; the scan's tokens are kept; a need that names a place the scan saw and dropped is
counted as a miss of the scan.

### J. The cut, the template and the generations (D113; after B)

One head on the strongest model writes the template. A program checks it before a round: every name resolves, and
new signatures build as stubs against their users. All places of a generation are written against one frozen copy
and the template cannot change while the round runs. A need for text is served by the program at once. A need for
the template waits for the round's end; all such needs are settled together by the one head; that makes the next
generation, in which only the places the change touches run again. A shared list (a registry, an index of exports)
is written by no place: each returns its entry and a program combines them. For a job too large for one head: the top
entries first, then one head per part with the top as fixed text.

Done when: the stub build fails on a template with a wrong signature and passes on a right one; a need for the
template raised in the middle of a round changes no running request and yields a next generation that reruns only
the touched places; the number of generations and the share of places that sent the template back are kept.

### K. The join (D118; after B)

A program applies all accepted changes of a generation to one copy, in any order. The whole check runs once
(`kit-check`), the tests the change can reach first; what failed before the job and what flickers is set aside by a
run made during the scan. On a failure: split the set of places to name the one at fault, swap in a spare, and only
then write anything again. Where each place passes alone and the pair fails, the two are made one place for the next
generation. One model look reads the whole change for agreement between places.

Done when: two different orders of applying give the same tree; a fault planted in one place is named by splitting;
a spare is swapped in before any rewrite; a fault of a pair makes the two one place.

### L. The wiring

One command: a request and a codebase in, a hand-back out, on a copy. Nothing new is built here.

## 5. The first whole run

When L exists, run the jobs of part G through the pipeline, once each to start with. Read from the kept facts:

| number | the design's name | read from |
|---|---|---|
| how often a first answer passes, per kind of place and model | q | the looks' results per attempt |
| the fault share of work that passes | e0 | faults found at the whole check and after the hand-back |
| what each look misses | m | planted faults caught per look |
| the time of one request and its spread | | timed requests |
| the share of the job that every piece passes one at a time | s | scan, template, whole check and hand-back over the whole |
| needs per place, after the scan and after one widening; the share that names the template | | the needs kept |
| generations to settle | | the generation tags |
| tokens in four kinds, weighed per model; elapsed time; faults after the hand-back | | against the shipped session on the same job |

The design has no figure for any of these. Its worked examples use assumed inputs.

## 6. Working backwards

Walk a finished job back from the end: the hand-back, the whole check, the join, the looks, the workers, the
template, the scan, the cut. Repair the last stage that misses, then run again. The design says beforehand what each
bad number means (its section 11):

| if the run shows | then |
|---|---|
| no shared read from the cache in any worker form, or a request's fixed load that cannot be made small | the prefix part (D112) falls, and with it the saving in what the meter charges. What remains is that decision's first alternative: each worker is handed its own text, fresh. Build on with that, and write it at the top of the build's result |
| a one-request worker costs no less per landed place than a short session, or more than about half the places still answer "I need" after one widening | the worker becomes a short session per place (v2's worker); the rest stands |
| more than about a third of the places send the template back in the first generation, or generations do not settle within three | independence cannot be made first; what remains is one session with readers |
| model looks miss nearly all of what programs do not test | only codebases with strong tests qualify |
| s above a half on most jobs | at most twice as fast: it does not pay for the parts |
| more faults after the hand-back than the shipped session leaves | the quality target is missed: the looks are the stage to repair |

Only after the pipeline holds: switch on the optional strength where the measured shares show a gain (variants,
second starts, the cascade of model strength), and go back to the field material for the one stage that holds
things up ([TRANSFER.md](../../research-tree/build/units/kit-redo/TRANSFER.md) lists every mechanism by field).

## 7. The doubts about v3, and what clears each

| doubt | cleared by |
|---|---|
| Nothing is built or measured, and everything hangs on how often one request with no tools writes a place right | the first whole run (q) |
| No extreme figure is carried over from the fields; only laws and arrangements are | the two platform facts in part C, then the paired runs |
| The cut and the finding of places rest on a partial reading | part B |
| The fields are used narrowly: the published parallel systems, chemistry and genetics; one text of the session-tree fields; about 150 fetched texts were read by nobody | after the first run, for the stage that binds only |
| One session wrote the design in one pass and nobody has attacked it | the whole run against the shipped session, not a review |

## 8. The only two parts that could do real damage

The step that writes into a person's files (part F), and the control program's stop at the usage meter's line
(part E): during the design round the meter was seen to move 43 points in ten minutes. No review is planned, of
these or of anything else. His ruling keeps adversarial review for parts like these two, so whether either gets one
once it is built is your call; nothing else qualifies. Either way their own tests, the "done when" lines of parts E
and F, are what protects them.

## 9. Rough size

An estimate from what earlier builds in this repository cost with Claude Code sessions, not measured on this kind of
code: about 265 million tokens for parts A to L, most of it in the six parts with invariants to hold (C, D, E, F, J,
K). The runs of section 5 are not in that figure: cost them when the pipeline's own spend per job is known. Your own
budget and way of working are yours to set.

## 10. Where the records are

| what | where |
|---|---|
| the design: the twelve sentences (section 4), the fifteen decisions (6), what is measured first and what ends it (11), the weakest points (14), what was not read (15) | [harness-kit-v3/ARCHITECTURE.md](../../harness-kit-v3/ARCHITECTURE.md) |
| the decision record behind it (if the two differ, the record wins) | [KIT-REDESIGN-HYPOTHESIS-2026-12-08.md](../../docs/program/hypotheses/KIT-REDESIGN-HYPOTHESIS-2026-12-08.md) |
| why v2 came out generic | [KIT-V2-DIAGNOSIS-2026-12-07.md](../../docs/program/KIT-V2-DIAGNOSIS-2026-12-07.md) |
| v2, for comparison | [harness-kit-v2/ARCHITECTURE.md](../../harness-kit-v2/ARCHITECTURE.md) |
| how each field's mechanisms carry into the kit | [TRANSFER.md](../../research-tree/build/units/kit-redo/TRANSFER.md) |
| kit v1 and its rules for sessions that start helpers | [harness-kit/README.md](../../harness-kit/README.md), [ORCHESTRATION.md](../../harness-kit/ORCHESTRATION.md) |
| the texts for the reading in part B, with addresses and the fetch command | [01-reading-sources.md](01-reading-sources.md), [01-reading-sources.tsv](01-reading-sources.tsv) |
| the plan's own record, with Bilal's words | [KIT-V3-BUILD-STATE.md](../../research-tree/build/KIT-V3-BUILD-STATE.md) |
| who has which branches and paths | [OWNERS.json](../../OWNERS.json) |

## 11. How this plan was made, and what it did not check

Written on 10 December 2026 by one Claude session on Bilal's PC. It read the v3 design in full. It compared v2 by its
outline, its diagram and v3's own comparison section, and did not read v2 in full. It did not read the field texts,
the transfer file or the code of kit v1; the table in section 3 is v2's. The order of parts, the "done when" lines
and the starting value for the cut rule are this session's, drawn from the design's text. The 24 addresses of the
reading's texts were checked on 10 December 2026 and all answered with the sizes listed; the fetch command was
checked to read its list, and was not run to the end. Nothing else on this page was tried.
