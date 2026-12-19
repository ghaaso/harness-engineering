# Kit v3: from the design to a pipeline that runs (state and plan)

Opened 2026-12-09 by session 0a4f6d29 (Fable; the model build's second top session, which the owner asked to look at
v3). It planned only: it started no helper, no session, no build, no run. The design is
`harness-kit-v3/ARCHITECTURE.md` (decisions D110 to D124; its section 11 is the order of proof, section 14 the weakest
points, section 15 what was not read). The round that produced it: `research-tree/build/KIT-REDO-STATE.md`.

## His words (verbatim, 2026-12-09; they outrank everything below)

> v3 seems Even simpler than V2, which makes me a bit doubtful about what's going on. I need you to actually look at
> this. Give me a concise answer quick.

Answered after reading the design in full: fewer parts on purpose and more reasoning than v2, with five doubts
(below). Then:

> Okay, I don't know whether the single request test or the two platform checks are worth it or not, but we need to
> clear these doubts and actually build a proper pipeline that could potentially give us extreme results. So yeah, plan
> towards working towards that. Understood. And I am forbidding you from starting unnecessary, meaningless adversarial
> reviews. We will only review something adversarially if that specific part of the pipeline or something will cause
> significant damage to us. Then we'll see about reviewing it, but no regular reviews and no running the whole pipeline
> after every small step. It would be much faster and better if we like built it all, then ran it, tested it, then
> progress backwards, etc., etc. Because so we, instead of wasting time, etc., etc., we could do this and uh, make up
> for where it's going wrong, and so that we can build the final proper pipeline that we could expect to give us
> extreme results.

In the journal: r58-1015.

## Read as

1. The aim: a pipeline that runs and could give extreme results; the doubts are cleared on the way, by building and
   running, not by more paper.
2. Build all of it first. The whole pipeline runs for the first time when every part exists. Then test, and work
   backwards from where it goes wrong.
3. No regular reviews. An adversarial review only for a specific part that could cause significant damage, and then
   it is his decision.
4. Whether the single-request test and the two platform checks are worth doing is not his to answer: it is derived
   (CLAUDE.md rule 7). Derived below.

## The five doubts, and what clears each

| doubt | cleared by | when |
|---|---|---|
| Nothing is built or measured; everything hangs on how often one request with no tools writes a place right (section 14, point 1) | the first whole run: the kept facts record, per place, whether the first answer passed its looks | stage 3 |
| No extreme figure is carried over; in the design's own example the token count falls by a small factor unless the fixed load of one request is small (section 10) | the two platform facts (does a worker read a shared prefix from the cache; the load of the leanest request), taken while the worker is built; then the paired runs | stage 2, first act of the worker unit; stage 3 |
| The two hardest decisions (D113 the cut and the template, D114 finding the work) rest on a partial reading of the code-structure material; his word of 9 December was that this reading is essential | one session with a fresh window reads that field whole and judges those two decisions again, before their parts are built | stage 1, beside the first wave |
| The fields are used narrowly (published systems, chemistry, genetics; one text of the session-tree fields; about 150 texts read by nobody) | not by reading everything now: after the first whole run names the stage that binds, the fields are searched for that stage only | stage 4 |
| One session, one pass, nobody attacked it | not by a review (his ruling): by the whole run on real jobs, paired with the vendor's session as shipped | stage 3 |

## Derived, not asked

- **The two platform checks: yes, but not as a stage.** They are a handful of requests whose usage fields are read.
  Their answers decide which form the worker is built in (a fork, a workflow agent, a request a program starts) and
  whether a shared prefix can be paid once at all (D112). Built without them, the central part may be built in the
  wrong form and built again. They are the first act of the worker's own unit.
- **The single-request test as a separate experiment: no.** The whole pipeline's first run gives the same number (the
  pass share per kind of place and model) together with every other missing number, because each part writes its
  kept facts (D121). The short session per place, the design's own fall-back (section 11, "what ends it"), is built
  only if that number comes out bad: that is working backwards.
- **The owed reading: yes.** It is reading by the one who decides (rule 9; his word of 9 December), not a review. It
  ends in an amendment to D113 and D114, or in "they stand".
- **Reviews: none planned.** Two parts are the only ones that could do significant damage, and are named here so that
  he can decide when they exist: the step that writes into the person's files (the hand-back), and the control
  program's stop at the plan's meter line (this round saw the meter move 43 points in ten minutes).
- **Our own build follows the design's first rule.** What more than one part must agree on (the forms of a request and
  an answer, a licence, the kept facts, the template's entries) is written first by one unit, as code that builds, and
  is closed while the parts are written side by side. That is what lets all parts be built without running the whole.

## The plan

Built in Rust beside kit v1 (`harness-kit/rust/`), which already has, built and tested but never used on a real
project: own copies and landing with an undo (`kit-unit`), the whole check side by side (`kit-check`), slots with
timeouts (`kit-queue`), token counts (`kit-tokens`). Not built, and needed: everything that runs a job.

Kinds and models by the tier routes; every start follows `harness-kit/ORCHESTRATION.md` (r58-0077). Each unit lands
through its own tests. No blind review. No whole-pipeline run before stage 3.

| stage | unit | kind, model | builds (design) | starts when |
|---|---|---|---|---|
| 1 | kv3-SHAPES | build-invariant, Opus | the shared forms, as code that builds: request and answer, licence, template entry, kept facts per place and generation, the tags of a generation (D111, D113, D121) | his go |
| 1 | kv3-READ | analyse, Fable | reads the code-structure field whole (the texts named in section 15 and the rest of that folder); judges D113 and D114 again; writes an amendment or "they stand" | his go, beside kv3-SHAPES |
| 2 | kv3-WORKER | build-invariant, Opus | the two platform facts first; then the one-request worker with no tools, its fixed answer ("change", "I need X", "the template is silent"), the tree of prefixes (D111, D112) | kv3-SHAPES landed |
| 2 | kv3-LOOKS | build-invariant, Opus | the row of looks (programs, the tests that reach a place, one model look), planted faults, discard and two tries (D116, D119) | kv3-SHAPES landed |
| 2 | kv3-CONTROL | build-invariant, Opus | the one outside program: starts and stops, the pace at the active limit, the set-back from the meter's line, the lap and second starts, the order of giving up, the switch for variants (D110, D115, D117, D120) | kv3-SHAPES landed |
| 2 | kv3-FACTS | build-invariant, Opus | the kept facts, the floors per job, the printed hand-back, the hand-back step on `kit-unit` (D121, D122, sentence 12) | kv3-SHAPES landed |
| 2 | kv3-JOBS | build, Sonnet | the set of real jobs on copies (his codebases and others), the same jobs run by the vendor's session as shipped, the read-out that walks back from the hand-back | kv3-SHAPES landed |
| 2 | kv3-MAP | build, Sonnet | the map and a licence per place per content version (D114) | kv3-READ returned |
| 2 | kv3-SCAN | build, Sonnet | the wide cheap scan (D114) | kv3-READ returned |
| 2 | kv3-TEMPLATE | build-invariant, Opus | the cut, the one head's template, the stub build, closed generations, the needs loop (D113) | kv3-READ returned |
| 2 | kv3-JOIN | build-invariant, Opus | assembly in any order, the whole check on `kit-check`, tracing by splitting, spares (D118) | kv3-READ returned |
| 2 | kv3-WIRE | build, Sonnet | one command that runs a job end to end from the landed parts; nothing new | all of the above landed |
| 3 | the first whole runs | his word, and a cap for the runs | a few real jobs, each also by the vendor's session; every missing number of sections 3 and 11 read from the kept facts | kv3-WIRE landed |
| 4 | working backwards | | from the hand-back towards the scan: the whole check, the join, the looks, the workers, the template, the scan, the cut; the last stage that misses its floor is repaired first; section 11's "what ends it" decides each fall-back; then the optional strength (variants, second starts, the cascade of models) is switched on where the measured shares show a gain, and the fields are searched for the stage that binds | after stage 3 |

Stages 1 and 2 run side by side as far as their needs allow: five units need only the shared forms, four wait for the
reading.

## Tokens (estimates from measured roles of other builds here; not measured on this kind of code)

Opus builder units 6 x 32.3 M [m: r57-0173] and the shared forms 10.6 M [m: r58-0110]: 204 M. Sonnet units 4 x 5.5 M
[m: `research-tree/ORCHESTRATION.md` section 3]: 22 M. The reading session 12 M [r: r58-0067, 7 to 14 M]. The
coordinating session about 25 M [m: r57-0173, 0.24 M a call]. **Expected about 265 M; the cap asked is 310 M** (every
part at its upper quartile together). No review is in the figure. The runs of stage 3 are costed after the build,
when the pipeline's own spend per job can be computed.

Meter read 2026-12-09 16:52 UTC: weekly 2 % all models and 2 % Fable, reset 2026-12-10 06:00 UTC; five-hour 7 %.

## What needs his word

1. His go on this plan and the cap for the build (asked 2026-12-09).
2. Later, each when reached: the first whole runs with their own cap (rule 3: a run is an experiment); a review of
   either of the two named parts, if he wants one.

## Not sure

- What a unit of this kind costs; the figures above are medians of other builds.
- Whether the platform lets a program start one-request workers at the width the design wants (section 11, facts 4
  and 5): found while kv3-WORKER and kv3-CONTROL are built.
- Whether D113 and D114 stand after the reading; if they change, the four units that wait for it change with them.

## Next

On his go: a fresh coordinating session (kind orchestrate-deep, Fable: its builders start helpers of their own) reads
`CLAUDE.md`, this file, `harness-kit-v3/README.md` and `harness-kit/ORCHESTRATION.md`, adds its own `Session` line and
the cap line here, reads the meter, and starts stage 1. Session 0a4f6d29 is past its window line and starts nothing
itself beyond that session.

## 10 December 2026: the teammate builds it (his words; they replace "Next" and the cap asked above)

> my teammate is supposed to build it make the plan and put it on github for her and also gimme link

So no coordinating session is started from this PC and no cap is asked of him for the build: her budget is hers.
The plan, written for her as a reader who has seen none of this: `handover/kit-v3-build-2026-12-10/00-README.md`
(parts A to L are the units of the table above, without unit codes; it adds the "done when" line of each part, the
table of what each bad number of the first whole run means, and a starting value for the cut rule, marked as this
session's). Committed and pushed on `bilal/build` by session 0a4f6d29. The repository is public.

His word after seeing that the plan sent her to him for the reading's texts (10 December 2026, verbatim):

> she shouldnt have to ask me for anything bro

Done on it: the hand-over now carries `01-reading-sources.md` and `.tsv` (the 24 public texts of the code-structure
field with addresses, each answered that day, and one fetch command) and the five questions the reading answers
(from `units/kit-redo/TRANSFER.md` section 9). Every point that was left to him is hers to settle and says so: the
branch, where the code goes, the languages, the codebases and jobs, the budget, and whether either of the two parts
that could do damage is reviewed. If no shared prefix is read from the cache, the plan names what remains (D112's
first alternative) and says to build on.

10 December 2026, later: he has not told her to start and wants the design completed first (what v3 left out made up, then a comparison of v1, v2, v3 and the final design). His words, what is left, and the plan to the final design: `research-tree/build/KIT-FINAL-DESIGN-STATE.md`. The hand-over on GitHub is unchanged until his go.
