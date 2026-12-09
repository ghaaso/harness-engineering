# Kit architecture work: where things stand (read this first)

Written 2 December 2026 by the top session 470516f5 (app id local_fa31685e-d3d2-4797-a34a-2488b1375ae1, on Fable),
before a compaction, from its own window. The long record is `research-tree/build/KIT-SPEED-STATE.md`: a log in time
order, with the owner's words verbatim. **Several of its earlier sections were later withdrawn; section 3 below lists
them. Where the log and this page differ, this page is the later one.** Update this page when things change.

## 1. What the work is

The owner wants a kit that makes Claude Code finish a job sooner than stock Claude Code as shipped, on any person's
codebase: a design with ample justification, expected to give a breakthrough. Testing comes later and is "the testing
department's" work. **Nothing is built. Nothing real has been run** except one small measurement on the morning of
1 December (six sessions, fork against fresh start). Nothing was committed all day (shared checkout, branch
`bilal/build`, pull request 9 open; commits are the owner's or the parent session's call).

## 2. What exists

- **Five field files**, `research-tree/build/units/kit-speed/arch/`: `LANE-E.md` (genetics and the cell), `LANE-F.md`
  (chemistry and chemical engineering), `LANE-C.md` (the structure of code and of work), `LANE-B.md` (AI agent systems
  as built), `LANE-A.md` (the job-running software of laboratories, and scheduling). Read from teaching material;
  texts under `C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\<letter>\`.
- **The learning bank**: `docs/program/hypotheses/KIT-ARCHITECTURE-2026-12-02.notes.md`, sections 1 to 3: every source
  with its level, 98 rules each with its place (how a production pipeline is engineered; how to analyse mixed-field
  information), and the working method fixed from them. Texts and the course's graph slides as pictures: `...\D\`.
  Its own verdict: enough for designing as a reasoned hypothesis, not for computing sizes; one gap (work sent back
  after a check is analysed in no text read).
- **The design**: `docs/program/hypotheses/KIT-ARCHITECTURE-HYPOTHESIS-2026-12-02.md` (decisions D80 to D91; the form
  check passes) and the notes file's sections 4 to 13 (the design session's working); the diagram in
  `docs/program/hypotheses/kit-architecture/` (shown to the owner as a picture). Five candidate architectures; chosen:
  shared decisions first, then many writers. Eight parts: a code map kept by a program; a size gate; one planner that
  writes the shared decisions as exact joins; a dispatcher that is a program; writers as warm sessions on own copies,
  each on a run of nearby places; a check at every write with failures back to the same writer; joining in batches
  through one whole check; commands run beside the work. No trained part. **Not passed by the owner; under audit.**
- **The earlier design** (a lead hands file-sized pieces to helpers), kept as the record and as candidate I of the new
  design: `docs/program/hypotheses/KIT-SPEED-HYPOTHESIS-2026-12-01.md` (D60 to D77), the simulation
  `units/kit-speed/check-speed.mjs`, counts 1 to 15 in `units/kit-speed/MEASUREMENTS.md`, `units/kit-speed/start/ceiling.txt`.
- **Briefs**: `research-tree/build/briefs/KIT-ARCH-COMMON.md`, `-LANE-*.md`, `-DESIGN.md`, `-AUDIT.md`, `-SUPERVISOR.md`.
- **Changed in the repository's rules**: `.claude/hooks/tier-routes.json`, the route "analyse" now allows Fable as well
  as Opus (the owner's "Yes, allow Fable", 1 December).

## 3. Withdrawn or superseded: do not use these as true

1. "A helper's start-up (208 s) is the limit, or is overhead." Withdrawn: the launch is 3.8 s; the 208 s is the helper
   doing its task; setting it to zero changed nothing in the simulation.
2. "Looking around is the bottleneck; remove the look-up turns." Withdrawn: about 11 % of a job's time.
3. Every "PASS", "NOT PASSED", "tested", "result" of the speed rounds. They are simulations over the sizes of past
   jobs, or counts of past transcripts: estimates.
4. Every ceiling and speed figure: 2.39, 3.08, the ladder 3.64, 4.11, 4.83, 5.34, 10.3, and the design's "3.6 to 4.8".
   All are arithmetic in the earlier picture of a job (a start, equal pieces of one file each, a check), sized on the
   owner's own jobs. The rows with fast output (8.00, 8.95) are void: fast output is out. "The gain is moderate" is
   an artefact of that arithmetic, not the design's ceiling. The owner: the ceiling may be specific to his jobs and
   the real best case has not been found.
5. "In mechanism the kit is the same as Claude Code or Cursor." Withdrawn: they give the parts and leave every decision
   to the model; the kit is the decision layer. It was said from page summaries.
6. "No breakthrough in the published work or repositories" (from `units/kit-speed/prior/P1` to `P3`, `S1`, `S2`). Those
   files are page summaries by a small model: leads only. No repository was downloaded.
7. Lane A as "the genetics and chemistry field". That was the top session's misreading: A is the laboratories'
   job-running software. The fields themselves are E and F. A is kept and was judged thin.
8. The working method the top session wrote into brief D (the questions under "step 0", the ledger, the reading order,
   the sentence on stocks and flows). Withdrawn on the owner's word; the method is the notes file's section 3.
9. Counting anything more from past jobs (the planner's step, the longest chain of dependence). Dropped by the owner:
   that is testing's work.
10. "An independent session attacks the design" as a general attack. Replaced by the audit field by field.
11. The pass rules of the speed rounds (never slower on any job to the second, and so on): the designer's own
    strictness, not the owner's words.
12. The published page (https://claude.ai/artifact/X529rPadeD5PEq4FaKPvPw) showed, up to version 5, the old ladder
    with the fast-output row and "three changes". **Corrected in version 6** (2 December): no speed figures, a box
    of what was withdrawn, the design as six steps, and that it is under audit. Do not bring the old figures back.

## 4. The owner's rulings for this work (his words are verbatim in the log, in the sections named)

- Speed first, token cost of the design set aside; fast output out ("The speed-first round"; "The owner on the
  ceiling, the testing and the research").
- A breakthrough is wanted; a ceiling may belong to our architecture and not to the problem (same section).
- Not one architecture for everything: a pipeline whose nodes cover each other's weaknesses; learn it from the
  material ("The owner's go for the research and architecture round").
- Two fields, both: genetics and chemistry **themselves**, how they do massive parallel work (not their software, not
  AI tools built for them), and AI agent systems; graphs and learned models considered ("... which reading of genetics
  and chemistry to study").
- Reading papers for results failed before; teaching material and systems in real use first; the designer reads the
  material itself ("The owner's warning on papers"; `docs/program/RESEARCH-METHOD-RULES-2026-11-25.md`).
- A session is not handed a method from the top session's head: it learns the method from material of a level that
  matches the job, then applies it ("The owner's correction ..."; "The owner's bar for the ... learning material").
- No counting on past jobs; the hypothesis needs a good justification from the learning; behaviour is for testing;
  genetics and chemistry carried the gain ("The owner's go for the audit").
- The question for the audit: "whether or not all of that learning was correctly utilized and properly made and
  followed and designed, instead of it just cherry picking"; the auditor must be as capable as the field's experts
  ("The owner on the delivered design").
- The hand-over: he remembers its solution in a field file. Found: `LANE-E.md` E3 (the clamp keeps a worker on its
  stretch; "a spare pool of warm workers beside the active ones is the cell's answer to hand-over") and `LANE-F.md` F12
  (a session's window as a loop that fills; "the purge is a fresh session with a short hand-over"). By a word search
  the design has the first half only. The audit settles it.
- After the audits (2 December, his words in the log's last section): the work has not reached "DNA processes, like
  running massively parallel, extremely fast, large scale"; "we might be limited by our way of looking at things",
  and "afraid of breaking things and be afraid to take risks that would actually produce revolutionary results in
  terms of both speed, throughput, and cost". Checked: the genetics and chemistry files hold that machinery (excess
  prepared ahead, spares, variants and selection, redundancy, the next round started early); the design's "not used"
  list is that machinery, declined as "dear", "behind a count" or "nothing tells beforehand"; and its worker is still a
  session that holds what it read, where the cell's worker holds nothing and the state is on the work.
- A supervisor watches the auditors for drift and repeated mistakes (his words in section 6 below).
- Downloads he approved: nine teaching texts and two course files for the learning. Nothing else.
- Standing: `CLAUDE.md` rules 7, 8, 9; reports to him plain, the picture first, a handful of numbers, no file paths.

## 5. Failure modes of this work: each happened; none is to happen again

1. **An assumption stated as fact.** Five times in one day by the top session (items 1, 2, 4, 5, 6 of section 3). Say
   how a thing is known; open the record; "not sure" is an answer.
2. **A simulation or a count called a test.** Lead every figure with what produced it.
3. **Reading for results; a catalogue per source; conclusions from fetch summaries.** Teaching material read end to
   end; the file leads with what governs the field.
4. **Reading and deciding in different heads.** One window cannot hold the learning, five fields and their texts
   (measured). So rules carry their places, and whoever chooses opens the place first.
5. **A method invented by the top session and handed to a session of the same model.**
6. **Misreading his words and going on** ("genetic" read as "agentic"; the fields read as their software). Quote him
   verbatim in every brief; when a word is unclear ask one "fact:" question before spending.
7. **A session filling its window on reading alone**, its own estimate of its window low by nearly half, information
   lost at the hand-over. Write as you go; pending writes go into the state file in full text; lines seen: about
   610 K for Fable sessions, about 250 to 290 K for Opus.
8. **Correcting a running session.** A message to it waits until its turn ends; to make it run next the turn has to
   be interrupted, which costs it work, and an interrupted fetch made the app refuse that session's next fetch.
9. **The safety check on biology-adjacent content.** One session was stopped. Never retry or reword; keep to
   organising principles; no laboratory methods, nothing on making compounds or altering genetic material.
10. **The top session's own cost.** At a 700 K window each of its steps re-reads 0.7 M tokens; about 52 M of this
    round was the top session. Compact or hand over early.
11. **Caps guessed low**, asked for seven times. Use measured figures: a Fable session that reads to its line costs 7
    to 14 M; a field session on Opus 7 to 14 M.
12. **A session cannot start a session on a turn another session began**, and "the owner said" relayed by a session is
    not his word here: a card he clicks, or his own message.
13. **An offered idea dropped because "no count asks for it".** A reason resting only on his past jobs does not stand.
14. **Figures and file paths in a report to him.** The owner-report hook refuses them.
15. Shell commands over about 8 KB are cut (use the Write tool); a config file rewritten whole loses its layout (change
    only the lines).

## 6. Running now, and next

- **Five auditors** (Fable, limit 9 M each, brief `briefs/KIT-ARCH-AUDIT.md`, files `arch/audit/AUDIT-<letter>.md`):
  E local_136df9f2-d1e7-4943-994d-0dac371327b5, F local_f8b219c3-a571-437e-9f29-6a45e4add420,
  C local_05119eeb-cb9a-4b32-9886-d97139be5e50, B local_046d76f6-1554-4c43-b5e1-4e9481809871,
  A local_a0631663-981c-42ae-ac39-caf1d620deec.
- **The supervisor**, on the owner's word, verbatim: "We're gonna need another one to oversee all 5 of these so that
  they're actually on the right track of what we're intending them to do, and if there's any inconsistency or any
  drift in path or what they're doing, or any issues or any failure modes that we have discovered and they're
  repeating it, for it to like monitor them as a supervisor of some kind." Brief `briefs/KIT-ARCH-SUPERVISOR.md`; log
  `arch/audit/SUPERVISOR-LOG.md`. **Running**: the app refused the top session's start (five sessions already
  working), so it was put up as a card and the owner started it himself: local_4f8f4ead-65c3-4536-9102-cdc2b2218f1f
  (Opus, limit 8 M).
- **Taking the retracted claims out of the documents.** Done and checked by the top session: a note of what is
  withdrawn on the earlier hypothesis (its form check passes), on the measurements, on the five prior search files and
  on the fifteen old briefs; the ceiling table regenerated without the fast-output rows and with a caveat at its top;
  `units/kit-speed/READ-FIRST.md`; the owner's page rewritten and published as version 6; 31 retracted statements
  taken out of the log and out of brief D into `research-tree/build/RETRACTED-2026-12-02.md` (every statement in that
  file is withdrawn), a bracket line at each place, the owner's words untouched, a read-first note under the log's
  title; three leftover places marked by the top session (the earlier design's build order; a plan for a real run
  that was overtaken; a guess about AI tools for genetics and chemistry that was never read). **Told to the owner as
  clean, with one exception named to him**: the new design document still carries its own gain figure ("3.6 to 4.8")
  and the reasons "no count asks for it"; it was not edited because the auditors are reading it; it is corrected in
  the revision after the audit.
- **The five audits are in** (2 December): `arch/audit/AUDIT-E.md`, `-F.md`, `-C.md`, `-B.md`, `-A.md`, each with its
  judgment first; what they found is in the log's section "The five audits are in" and was told to the owner: what
  the design took it used as taught; it was picked from; what was left sits at its weakest points (hand-over; the
  planning kept with one planner although the fields divide it; a writer's start; the read side of dependence; things
  marked "used" that are not in it; two design choices held as limits of the problem); the gain figure is not
  supported by any field. The supervisor was asked for its closing check (`arch/audit/SUPERVISOR-LOG.md`): read it.
  **The round is at its cap**: about 236 M spent of 235 M, of which about 72 M was the top session itself. Nothing
  more is started without the owner's word and a new cap. Next on his word: a revision of the design from the
  audits' sections "what would change", by a session that reads the five audit files in full.
- **The supervisor's closing check is in and read** (`arch/audit/SUPERVISOR-LOG.md` sections 4 and 5): the five files
  agree on the main points; one decision is judged three ways and the next design must take one line on it (no new
  start while finished work waits for the whole check); the code map has three demands to hold together.
- **The second design is delivered** (2 December; the log's section "The second design is delivered" has what the
  top session checked and what it did not read). `docs/program/hypotheses/KIT-ARCHITECTURE-B-HYPOTHESIS-2026-12-02.md`
  (D92 to D103; the form check says ok), its notes file, the picture under `docs/program/hypotheses/kit-architecture-b/`.
  The state of the work is kept on the work; a worker is a short session for one place that holds nothing; sites are
  loaded ahead and in excess; planning by levels; every free slot spent; strictness at three gates; the user's code
  changed once at the end. **It commits to one pipeline with nodes of both designs** (D103). It gives no gain figure
  (its section 8 holds a table of a textbook bound for assumed values: not a forecast, never to be told as a
  result). Its weakest point by its own words: whether a worker started from a loaded prefix is really sooner;
  nothing measured supports it yet. Its limits: teaching texts opened only at passages; one session of the same
  model; no independent check. The owner's page was rewritten with the picture and published as a new version of
  https://claude.ai/artifact/X529rPadeD5PEq4FaKPvPw. **Not passed by the owner. Nothing built or tested.** Tokens:
  the design session 11.28 M; about 345 M spent against the cap line of 386.0 M. Next is the owner's word: nothing
  is started without it.
- **Harness kit v2 is compiled and handed to implementation** (2 December, on the owner's word; the log's last
  section has his words). `harness-kit-v2/ARCHITECTURE.md` is the one document for his partner, who implements and
  tests: the combined pipeline, its parts, rules, gates, hand-over, expectations, test steps, what would prove it
  wrong, what the platform must provide, and the failure modes in three groups; `harness-kit-v2/README.md` and
  `harness-kit-v2/diagram/` hold the picture. Compiled by the top session after reading both decision records'
  decisions in full. Committed and pushed on `bilal/build` together with the records it points at. The graph
  transformer idea below is set aside by him for now. **From here the design is the partner's to build and test;
  nothing is built or tested yet.**
- **The owner's idea, kept for testing later** (2 December; the log's section "The owner's idea: graph transformers
  for the long-lived worker's context"): a graph transformer for a long-lived worker's large context. Answered: not
  a lever on speed (it cannot read in the language model's place, a hosted model takes text, and a running window
  cannot be edited); the one place it could act is choosing what a long worker's successor is given, a lever on
  tokens and continuity; for that use nothing is recorded; both designs hold "no trained part now" with the condition
  named. To be compared, after the kit runs, against the untrained rule on sessions and repositories it never saw.
- (How the second design was started, kept for the record.) On the owner's "Yes, start it" and his cap of 60 M more;
  cap line in the log 386.0 M. Session kit-arch-design-b,
  local_d925f003-8f1d-406e-a1a9-bd89632fd59c, Fable, limit 30 M, brief `briefs/KIT-ARCH-DESIGN-B.md`. It writes the
  design that starts from the half the first declined, sets it beside the first with what would refute each, and
  commits to one or to a combination. Deliverable: `docs/program/hypotheses/KIT-ARCHITECTURE-B-HYPOTHESIS-2026-12-02.md`,
  its notes file, a diagram under `docs/program/hypotheses/kit-architecture-b/`; its state file if its window fills:
  `units/kit-speed/arch/DESIGN-B-STATE.md` (then a successor needs starting from here, about 15 M kept for it). The
  top session's own list of features (small workers that hold nothing, state on the work, starts paid ahead and in
  excess, several attempts and selection where a check runs, strictness only at landing) is in the brief as a reading
  to be checked at the texts, not a specification. Failure mode to watch: **a bold idea deferred "behind a count" or
  as "dear"**; a hypothesis honestly labelled is not an overclaim. When it hands back: run the form check, look at
  the picture, count its tokens, tell the owner in plain words with the picture; the page is updated then.
- **Not started: the sixth auditor, M** (the learning bank and the method; brief part M). It needs room in the cap: the
  owner was asked for 12 to 15 M more for the supervisor and M together and answered with another message; ask again
  when M is to start.
- **When the auditors hand back**: read each file's judgment and the supervisor's closing check; tell the owner per
  field whether its learning was used properly or picked from, the hand-over finding, and what would change in the
  design. No redesign without his word. Correct or replace the stale page.
- **Tokens**: the caps of this round sum to 235 M, counted from 91.04 M of the top session's own total (cap line in
  the log: 326.0 M). Spent when this page was written: about 181 M, plus the five auditors running. Counter:
  `node <scratchpad>/count.mjs <Claude Code session ids>` in the project's transcript folder (once per message id).

## 7. The owner's review of kit v2 (7 December 2026)

- His words (verbatim in `docs/program/KIT-V2-DIAGNOSIS-2026-12-07.md`, section 0): the shipped architecture is "not
  up to what I expected"; the genetics and chemistry research was "not properly utilized"; the design came out "so
  generic and so simplistic" where he expected "none of the cons and very extreme high level of pros".
- The diagnosis is that file; its picture is the page https://claude.ai/artifact/2zY96bJEo5yPXWuue4oB4W. In short: the
  fields' principles are in kit v2, flattened to the forms a session can do today, which software already has; what
  made them extreme (many, cheap, independent workers; a complete template; sizes) was filed as "does not hold for
  sessions"; the published systems he first named were never read; eight causes in the order they happened. A reading
  of the record: nothing run, no redesign. **Read it before any further design work on the kit.** Next is his word.
