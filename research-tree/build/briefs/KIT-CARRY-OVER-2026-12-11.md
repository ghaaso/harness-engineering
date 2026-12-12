# Nothing valuable lost: carry the earlier work into the final pipeline: the brief (11 December 2026)

Written by the kit's coordinating session (the positions session, now 8101adee, Fable) on the owner's word. One
session works from this file, with reading helpers. His words in section 1 outrank the rest.

## 1. His words (verbatim, 11 December 2026)

On the picture of the final pipeline:

> Okay, wait, I'm looking at the pipeline and I'm not seeing, let me know if I'm wrong, the genome stuff, the chemical engineering stuff, the positioning, the very good splitting of jobs that we do, the splitting of work, etc., etc. A lot of stuff is just not here. All the optimizations we did, the graph stuff we did, they're kind of missing here, and I'm not seeing why. And if correct me if I'm wrong, uh, everything from the design to the theoretical calculation, the formalized, and all we have left is to actually experiment and test it on real, variously long running jobs to actually get measurable outputs that we could publish a paper on and set up as a harness kit reliably. Am I right?

After he was told that the two sessions which put the final pipeline together had not read the design of 10 December:

> Okay, so whatever was lost, this means what we have right now is still not the best pipeline and design that so our competitions could be much better since those things were not carried over. Please take a look carefully into what else was valuable and was not carried over here so that we can have a good accurate pipeline and we won't lose any work. Understood? Like we have to be very good about this and careful, I would say, I suppose.

("competitions" is how his speech was written down; read as "computations" [mine].)

Asked "cap: ... Run it with a cap of 45 M?", he answered: "Yes, 45 M (Recommended)".

Earlier the same day: "splitting the code into independent pieces is not a problem anymore. We solved that with the
positioning and the the genome and the chemical engineering, all that cross field work. The surrounding
infrastructure of that work is what is our problem". His other words of 10 and 11 December are verbatim in
`research-tree/build/KIT-POSITIONS-STATE.md` (its last sections). His standing notes that bear on this work (project
memory): "Build on prior sweeps", "Cross-field design at full strength", "Read the material yourself", "Don't narrow
the question", "Diagrams: pipelines, not flat boxes".

## 2. What was found

- The final pipeline is `docs/program/hypotheses/KIT-FINAL-PIPELINE-AND-FORMULA-HYPOTHESIS-2026-12-11.md` (D260 to
  D271; on paper; not passed by him). It was put together from the 29 issues of the kit as built and their repairs:
  the architecture design (`KIT-ARCHITECTURE-FLAWS-HYPOTHESIS-2026-12-11.md`, D234 to D249), the five field designs
  (`KIT-FIELD-1-…` to `KIT-FIELD-5-…`, D184 to D233), the redo of failed rounds (`KIT-ROUNDS-FROM-CAUSE-…`, D250 to
  D259), and the positions cut as its given (D261, from D157 and D161).
- The cross-field mechanisms are in the earlier designs: `docs/program/hypotheses/KIT-FINAL-HYPOTHESIS-2026-12-10.md`
  (D125 to D154, about 5,000 lines: the genome pipelines, the process industries, the pinch and the transport rule,
  and more), `KIT-POSITIONS-HYPOTHESIS-2026-12-10.md` (D155 to D164), `KIT-POSITIONS-RECHECK-2026-12-10.md` (D165 to
  D173, the graph theory), and before them `KIT-REDESIGN-HYPOTHESIS-2026-12-08.md`.
- Both sessions that made the final pipeline say so themselves: "Not read: the final design's long file" (line 876
  of the architecture design, line 583 of the final pipeline). The final pipeline's text names none of the genome or
  chemical-engineering mechanisms (searched). The brief the final pipeline session was given named the positions
  design and not the final design of 10 December: the coordinating session's omission.
- So it is not established, for any cross-field mechanism but the positions cut and "fix first what crosses pieces",
  whether the final pipeline keeps it under another name, replaces it on a stated ground, or lost it unseen. And
  nobody has checked the work of the other tracks against the final pipeline at all.

## 3. What you do

Two rings. Ring 1 you read yourself, in full. Ring 2 is first listed by reading helpers, then read by you where it
matters.

**Ring 1: the kit's own designs, decision by decision.**

1. Read, yourself and in full: the final design of 10 December (all of it, D125 to D154 with their laws and sizes),
   the positions design and its recheck, the redesign of 8 December. Then the final pipeline, the architecture
   design, the rounds redo and the five field designs. `research-tree/build/KIT-CURRENT-FACTS.md` is the one source
   of facts; where an older design's figure differs, that file is the later one (the older designs rest on a plain
   session at about 180 s a place, which is overturned).
2. The table, part 1 (`research-tree/build/units/kit-final/CARRY-OVER.md`): every decision and every mechanism of
   the earlier designs, one row each: its field, its law and sizes, its decision. Against it, what the final
   pipeline does with it: kept (stage and decision), kept under another name, replaced (by what, and on which
   stated ground: a measurement, a later decision's own reason), or missing with no ground stated anywhere. A small
   program lists every decision heading of those files and checks that each has a row; its output is kept beside
   the table. The 10 December design had its own carry step from the designs before it
   (`research-tree/build/briefs/KIT-FINAL-STEP3-CARRY.md`, that round's state
   `research-tree/build/KIT-FINAL-DESIGN-STATE.md`): what it marked as kept from earlier work is checked against
   the final pipeline too.

**Ring 2: every other track.**

3. At the start, before your own reading, start the reading helpers (kind read, Sonnet), one a track, all together;
   read `harness-kit/ORCHESTRATION.md` sections 1 to 4 first. Each gets its limit line
   `token limit 3 M (expected about 1.8 M, basis hc1-0110)`, no helpers of its own, one output file under
   `research-tree/build/units/kit-final/tracks/`, a return under 2 K tokens. Each lists, in one fixed table, what
   its track produced that a job pipeline could use: the mechanism or result in one line; what it gains and how
   that is known (measured, counted, quoted, hypothesis, overturned); the file and lines. The tracks and where each
   starts (a path that is not found is said so and looked for by name):
   - a. the record book's rules for work side by side: `library/INDEX.md` and the records it names (checks and
     slots, batching, writers on one file, windows and pacing, the tree's shape);
   - b. the session tree: `docs/program/hypotheses/CONTEXT-TREE-PIPELINE-2026-12-02.md`,
     `research-tree/build/units/ctree-audit/AUDIT.md`, `research-tree/build/ctree-tester/RESIZE-RESULT.md`;
   - c. locating the code a job touches: `docs/program/GRAPH-TEST-RESULT-2026-11.md`,
     `docs/program/GRAPH-V2-DESIGN-2026-11.md`,
     `docs/program/evidence/harness-bottlenecks/graph2/embeddings/COORDINATOR-REPORT.md`, the knowledge-store design
     of November, `research-tree/build/MODEL-BUILD-REPORT-2026-12-02.md`;
   - d. the first kit and what enforces it: `harness-kit/README.md`, `harness-kit/RESULTS.md`,
     `research-tree/build/ENFORCEMENT-TABLE.md`;
   - e. the kit's designs before the redo: the `KIT-*` files of 30 November to 2 December in
     `docs/program/hypotheses/`, and `research-tree/build/KIT-ARCH-CURRENT.md`;
   - f. where time and tokens go: `docs/program/HARNESS-BOTTLENECKS-2026-11.md`,
     `docs/program/TOKEN-BOTTLENECK-2026-11.md`, `docs/program/HARNESS-V2-DESIGN-2026-11.md`.
4. The table, part 2: every row of the helpers' lists, with what the final pipeline does with it: in it (which
   stage); a part of the harness of its own that connects to it (at which stage; his ruling of 11 December on the
   parts: the session tree is judged on quality at the same cost, the kit on speed, a further part on tokens); or
   missing. A helper's list is a lead, never the basis: before anything of ring 2 goes into the corrected pipeline,
   read its cited lines yourself.

**Then, for both rings.**

5. Each missing one is settled from the record, not put to the owner: a mechanism a measurement overturned stays
   out, with the measurement named; one with no ground against it goes in at full strength, with its law and sizes,
   at its stage. Conflicts with a later decision are settled from the fields' own laws (`docs/program/learning/`),
   as the earlier designs did.
6. The corrected final pipeline, as a new document beside the old one, which is not edited:
   `docs/program/hypotheses/KIT-FINAL-PIPELINE-CARRIED-HYPOTHESIS-2026-12-11.md` (decisions from D272;
   `node tools/check-hypothesis.mjs <file>` passes): the whole pipeline stage by stage, every mechanism under its
   stage with the field or track it came from, and how it connects to the other parts of the harness.
7. The formula. For every mechanism put back or changed: which term or input of
   `C:/Users/User/Documents/projects/kit-sandbox/scripts/v2/formula/final/model.mjs` it touches. If any does,
   change a copy under `scripts/v2/formula/final/carried/`, run the same sweeps (the views by structure; jobs of 1
   to 8 plain-session hours; time stays out of the inputs, by his ruling), and say what moved and by how much. If
   none does, say so plainly.
8. The picture, as a diagram file and not a page:
   `research-tree/build/units/kit-final/final-pipeline-full.svg`. His notes on diagrams: the first glance shows the
   pipelines and how they connect; each pipeline is a short chain of named steps; under each step its mechanisms
   are folded in as short lines, each with the field or track it came from; nothing is cut; no wall of one-line
   boxes. Two levels in the one file: the harness as its pipelines (the kit's job pipeline, the session tree,
   locating, what enforces), and the kit's job pipeline in full. The split is shown as what it is (the map of
   positions, the rule, the kinds of piece), not as one small box. The first picture,
   `research-tree/build/units/kit-final/final-pipeline.svg`, rendered clean and is the place to start; look at
   yours once as rendered (project memory "Local page build and preview") before you report.

Not done here: no model run but the reading helpers, no pipeline run, no test of a job, no install or download.
Every computed figure is an estimate and is called one.

## 4. Files, limits, report

- State file `research-tree/build/KIT-CARRY-OVER-STATE.md`, first lines `Session <first 8 characters of your session
  id>` and `Cap 45 M tokens`; what you read in full and what in part; kept current. A hand-over note in the shared
  notes folder. The facts file is the coordinating session's: do not change it.
- Kind analyse, model Fable (one session has to hold the earlier designs and the final pipeline in one window);
  helpers of kind read on Sonnet. `token limit 45 M (expected about 36 M: your own window 22 M, six reading helpers
  11 M, further reading 3 M; basis: the Fable sessions of 11 December at 6 to 11.5 M with far less reading, and
  about 330 K tokens of reading here; helpers by hc1-0110)`. The cap holds everything: you and your helpers. Count
  from the transcripts (input, cache writes, cache reads, output, once a message id).
- The meter, read on 11 December just before this brief was written: weekly all models 64 %, weekly Fable 76 %,
  reset 17 December 06:00 UTC. Read it yourself in a message before the helpers start. Fable is the scarce line: at
  most 27 M of the cap on your own window; few, large calls; no waiting loops, the helpers notify you. At the cap:
  stop, write what is done, ask with "cap:".
- You share the checkout: touch only your own files; commit nothing; never stash, reset or switch branches. No
  project name, path, identifier or code goes into a web search or an outside request. Design questions are not put
  to the owner.
- Your last message is for him: at most six short lines in plain words, at most three numbers: how much was already
  in, how much was missing and is put back, how much stays out and why in a word, and whether the computed gain
  moved. Then the picture. No file paths, no record ids.
