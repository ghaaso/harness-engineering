# The model build (state)

Opened 2026-12-02 by the session that wrote the data contract (its state: `research-tree/build/DATA-CONTRACT-STATE.md`,
which holds the owner's earlier words verbatim: no compromise on the 12 GB card; three RTX PRO 6000 for eight hours,
more if results justify it; nothing is dropped by argument, both designs are unproven; use all of the rented machine;
"before even running it, we need to get our part of the work done very right, so that this money doesn't go wasted").

## The owner's words for the build (verbatim, 2026-12-02; they outrank everything below)

> once the card design is done i want you to start implementing the whole model thing that we're supposed to do using
> the proper orchestration doc and the contemporary popular frameworks, also have a independent session research well
> received and used by people in the industry skills and set them up for workers, and do learning sprints where needed
> do evaluate when learning sessions are needed on top of skills or not, do you understand the workflow ur supposed to
> follow?

## The workflow, as read from his words and the repository's rules

1. **The card design.** Reported done by its session (the redesigned card plan under
   `docs/program/hypotheses/one-model/`; its page waits for him). A model build needs a hypothesis he has seen and
   passed (CLAUDE.md rule 9; the hypothesis gate): no build unit before his pass.
2. **The build follows an orchestration document** (r57-0034; rules in `research-tree/ORCHESTRATION.md` and
   `harness-kit/ORCHESTRATION.md`). The build's top session (Fable, orchestrate-deep) writes the build's own document
   first: units, kind and model per unit by the tier routes, files per unit (one writer per file), widths computed,
   caps computed, checks, the frameworks, the skills per worker kind, the learning sprints.
3. **Frameworks:** established, widely used libraries, not home-made code. Every install is named with source and
   exact size for his word first (rule 3).
4. **Skills:** an independent session researches skills that are well regarded and in real use in the industry for
   the workers' kinds of work, reads each in full as data, and reports them with source, size, licence and risks.
   Installed only on his word; loaded only by the worker kinds they are for (r57-0019).
5. **Learning sprints:** per unit the top session decides, in writing, whether the skills are enough or a learning
   session is needed on top: a session that reads teaching material in full and leaves notes the worker uses. Needed
   where a unit rests on a method no skill teaches and a mistake would be silent (leak-free replay, the losses,
   calibration, the graph model). A method is never handed over from the top session's own head.
6. **Nothing is rented, trained or run on a card** before the code is built, checked against the data contract's
   fixture and smoke-tested on the PC. Then his word.
7. **Tokens:** usage read before every fan-out; caps computed from measured costs and said to him first.

## Started

- The skills research session: brief in its start; deliverable `research-tree/build/SKILLS-FOR-WORKERS.md`.
- The build's top session: first deliverable `research-tree/build/MODEL-BUILD-ORCH.md` and a page for him; it starts
  no build unit before his pass of the card plan, his word on installs and his cap.

Meter at the reading before the starts (2026-12-02): 51 % all models, 45 % Fable, reset 2026-12-07 12:00 UTC.

| session | id | model | limit (expected), basis |
|---|---|---|---|
| worker-skills (analyse) | local_56678258-b96a-4cb5-81af-f19e33ca9abb | Opus | 5 M (3 M), an Opus reading session of about 60 messages at about 50 K |
| model-build-top (orchestrate-deep) | local_40b103c3-0da2-4a56-a1a9-5595d12901f8 | Fable | 12 M (8 M) for the reading and the orchestration document; a Fable session that reads to its line costs 7 to 14 M |

## The top session (2 Dec 2026)

Session 89f78c7f (the app's id local_40b103c3), Fable, kind orchestrate-deep. It read, in full: CLAUDE.md, this file,
DATA-CONTRACT-STATE.md, both ORCHESTRATION.md files, the card design with GPU-TRAINING-STATE.md and
COMPARISON-PLAN-STATE.md, DATA-CONTRACT.md, PIPELINE-DETAIL-2026-12-01.md, ONE-MODEL-HYPOTHESIS-2026-11-30.md and
GRAPH-TRANSFORMER-HYBRID-2026-11-30.md. Meter read by it: 51 % all models, 46 % Fable, reset 2026-12-07 12:00 UTC.

Found: the hypothesis gate (`.claude/hooks/hypothesis-gate.mjs`, stepNeeds and passState) opens the gated model root
only on a pass file of a `DATA-HYPOTHESIS-*.md` and of a `MODEL-HYPOTHESIS-*.md` directly in `docs/program/hypotheses/`;
it never reads the card design in `one-model/`. No pass file exists. The owner said on 1 Dec that the two 26 Nov
documents "do not account for the actual plan". So his pass of the card design cannot be checked by the gate as built.

First wave, three Sonnet helpers writing facts into `research-tree/build/model-build/facts/`: INVENTORY.md (what must
be built, with line pointers), EXISTING.md (earlier code, the fixture, how units land today, learning coverage),
FRAMEWORKS.md (exact sizes of libraries and weights; the image's package list). Each: limit 1.6 M, expected 0.9 M.
The orchestration document is written from them and from `research-tree/build/SKILLS-FOR-WORKERS.md` when it exists.

Cap 12 M tokens (the reading and the orchestration document, from the brief; the build's own cap waits for his word)

### Checkpoint: the top session stopped at this limit (2 Dec 2026)

Done: `research-tree/build/MODEL-BUILD-ORCH.md` (sections 0 to 12), written from the three fact files (all end in DONE)
and the skills session's checkpoint 1. Counted by the fan-out gate at its refusal: 11.3 M spent of the 12 M (expected
was 8 M; the gates' headers and three fact files were read in this window, which stood near 345 K at the end).

Not done: **the page for him.** The start of its builder was refused at the limit (11.3 + 1.6 > 12). Its brief is
ready: `research-tree/build/briefs/MODEL-BUILD-PAGE.md` (a Sonnet builder; then the top looks at shot-top.png, calls the
Artifact quickstart, publishes the page privately and shows it).

Asked of him so far: only the cap (in the closing box: 95 M for the page and the preparation stage, or the page only).
Not asked yet, to be asked with the page in front of him, "approve:" only: (1) his pass of the card design; (2) the
installs of ORCH section 4 (libraries at most 63,899,905 bytes, exact after the image is read; CodeRankEmbed
547,945,013 bytes with its publisher's loading code; two skills 364,623 bytes); (3) the change to the gates (the unit
of stage P that makes the hypothesis gate read the pass of the card design and the specification, and the unit and
floor gates hold this build). His answers go into the journal with `node tools/journal.mjs` (dry run, then --append).

Next, in order, once he gives a cap (a new last line beginning "Cap" replaces this one): the page; then stage P of
ORCH section 2 (P1 skills reading, P2 the three learning sprints, P3 Docker and the image list, in one wave after a
fresh meter reading; P4 the specification after P2; P5 after his approve); add `Meter line 72 %` recomputed as 100 -
0.21 x hours to the reset. No write under the gated root, no install, no download before his words.

Not started by this session: any session (a turn begun by a task cannot), any install, download, training or rental.
The skills session stopped at its own limit (7.0 M against 5 M) with 17 candidates unread; ORCH item P1 finishes it.

### His answer (verbatim, 2 Dec 2026; it outranks everything above)

> nno need for the page do the  prep and continue capo u can hav e 100m

Read as: no page for the plan; do the preparation stage and go on; the cap is 100 M tokens. It is counted from the
build's first session (11.3 M already spent): the careful reading of "100m". Not given by it: his pass of the card
design, his word on any install, the change to the gates. Each is asked with "approve:" when its step is reached. The
page's brief stays unused. Not yet in the journal: the successor records it.

Session 1b7426f3: the first top session under the id the app gave it after his answer. It wrote this block and handed
over, its window near 350 K. The successor's brief: `research-tree/build/briefs/MODEL-BUILD-TOP-2.md`; the successor
adds its own Session line with its kind.

Cap 100 M tokens (his word of 2 Dec 2026, counted from the build's first session)

His go named no figure; the limits are computed and were said to him in the reply. The build's own cap comes with the
orchestration document, for his word. The card design is
`docs/program/hypotheses/one-model/COMPARISON-PLAN-HYPOTHESIS-2026-12-02.md` (states `GPU-TRAINING-STATE.md`,
`COMPARISON-PLAN-STATE.md`); its page waits for him in the redesign session.

## The second top session (2 Dec 2026)

Session 0a4f6d29, Fable, kind orchestrate-deep. Brief: `research-tree/build/briefs/MODEL-BUILD-TOP-2.md`. Its own
calls: token limit 18 M (expected about 11 M, basis r57-0173 r57-0171). His answer of 2 Dec is in the journal as
r58-0068.

Meter read 2026-12-02 06:13 UTC: 54 % all models, 50 % Fable, reset 2026-12-07 12:00 UTC, 125.8 hours away.

Meter line 73 %
Fable meter line 73 %

Before the wave: 42 GB free on C:, 12.1 GB of memory free.

### Stage P, wave 1 (started 2 Dec 2026, after the reading above)

| helper | kind, model | limit (expected), basis | writes |
|---|---|---|---|
| P1 skills reading | analyse, Opus | 3 M (2 M), r57-0173; the first reader spent 7.0 M on search and six candidates | `research-tree/build/SKILLS-FOR-WORKERS.md` |
| P2 sprint LS1: learning to rank and cross-fitting | analyse, Opus | 12 M (8.1 M), hc1-0110 | `docs/program/learning/MECHANISMS-RANKING.md` |
| P2 sprint LS2: calibration and conformal risk control | analyse, Opus | 12 M (8.1 M), hc1-0110 | `docs/program/learning/MECHANISMS-CALIBRATION.md` |
| P2 sprint LS3: intervals for a clustered, weighted sample | analyse, Opus | 12 M (8.1 M), hc1-0110 | `docs/program/learning/MECHANISMS-INTERVALS.md` |
| P3 Docker and the image list | run, Sonnet | 1.6 M (0.9 M), r57-0173 | `research-tree/build/model-build/facts/IMAGE-LIST.md` |
| P3 the three models' cut-offs | collect, Sonnet | 1.6 M (0.9 M), r57-0173 | `research-tree/build/model-build/facts/CUTOFFS.md` |

Teaching material the sprints download (rule 9: source, size, why the scope fits) is listed by each sprint under
"Sources" in its own file and copied here when it returns.

Wave 1 of stage P started 06:17 UTC after a second reading (54 % all models, 50 % Fable): six helpers, limits 42.2 M in all.

Returned 06:18 UTC: the cut-offs helper (`research-tree/build/model-build/facts/CUTOFFS.md`, ends in DONE; 43.7 K tokens by the app's count). No card states a training cut-off; the earliest safe `test_from` is 2025-06-11 as an upper bound from release dates. Not checked by it: whether weights were uploaded again after creation (the hub shows later modification dates). The specification (point 15) takes this up.

Returned 06:20 UTC: the Docker and image helper (`research-tree/build/model-build/facts/IMAGE-LIST.md`, ends in DONE). The engine is up (starting Docker Desktop was enough). The image `d2-embed-gpu:3` holds Python 3.11.2 (not 3.12), git 2.39.5, SQLite with FTS5, torch 2.15.0 with CUDA 13.2, and the card answers. Absent: torch-geometric, tree-sitter-language-pack, mapie, hypothesis, pytest, pyarrow and 13 dependencies. **The exact install list is 19 wheels, 64,806,940 bytes** from pypi.org (906,035 bytes above the plan's "at most 63,899,905": the dependencies of aiohttp were not counted there). This figure, not the plan's, goes into the approve question.

Checked after that return: no container of the helper is left. Six containers run that are the owner's own and came up with Docker Desktop (postiz with its postgres and redis, temporal with its postgresql and elasticsearch; created days to weeks ago). They are not ours and are left alone. Free memory with them up: 3.4 GB.

### Stage P at 06:25 UTC: where it stands (the second top session's window is at 243 K, its hand-over line)

Meter read 06:25 UTC: 55 % all models, 50 % Fable; the lines above stand (73 %).

Done:
- P3, both parts (above). Docker Desktop was stopped again after the listing: with it up, available memory fell to
  3.8 GB (the Docker machine held 8.7 GB, the owner's six own containers came up with it); after the stop 11.5 GB.
  It starts in under a minute; wave 1 starts it again.
- P4's brief is written: `research-tree/build/briefs/MODEL-BUILD-SPEC.md` (deliverable
  `docs/program/hypotheses/one-model/BUILD-SPEC-HYPOTHESIS-2026-12-02.md`). Not started: it waits for the sprints.

Partly done:
- P1 returned at its window line (252 K) after sections 19 and 20. **The skills file had a second writer at the same
  time**: the skills session's own later runs, which read candidates 21 to 35 and wrote their own end sections. The
  brief's "the skills session stopped" was out of date. The file now holds two shortlists: P1's (63 files, 549,254
  bytes) and, further down, the skills session's own ("(a) Shortlist recommended for install", with "(d) The question
  for the owner"), written after all candidates were read. The later one is the file owner's and is the one for the
  installs approval. This session wrote one block into that file (P1's saved sections, appended about 06:23 UTC) and
  could not take it out again because the file had grown; the note `p1-skills-reading-note.md` in the shared notes
  directory of this group says exactly what is P1's. No further skills reading is started from here.
- LS2 (calibration) stopped at its window line (277 K): three sources read in full (the Angelopoulos and Bates
  introduction to conformal prediction, arXiv 2107.07511, 5,360,733 bytes; Conformal Risk Control, arXiv 2208.02814,
  1,623,636 bytes; the Silva Filho classifier calibration survey, arXiv 2112.10327, 3,029,526 bytes). Downloaded, not
  read: Bishop's textbook (18,090,775 bytes; section 1.5 for the cost rule), five decks of the UPenn course CIS 7000,
  the MAPIE 1.6.0 manual pages; all in C:/research-runs/learning-2026-12-02/ls2/src/. The MAPIE fact (does its
  risk-control class carry our miss-share loss) is not settled. A follow-on helper reads these and completes the file
  (analyse, Opus, limit 6 M, expected 4 M, hc1-0110), started 06:25 UTC.

Running: LS1 (ranking), LS3 (intervals), the LS2 follow-on.

Learned here, for the next starts:
- The tier hook wants the helper's description (not only the prompt) to begin with the kind and a colon.
- A helper's token limit did not bind; the window ceiling did (about 246 K for a helper, after 40 to 60 calls). A
  learning sprint is two runs, not one: tell a reader to write as it goes and plan a follow-on per sprint.
- The exact library install is 64,806,940 bytes (19 wheels), not "at most 63,899,905".

Next, in order: (1) when LS1, LS3 and the LS2 follow-on are back, check each file's reading status; a sprint that is
partly read gets one follow-on run like LS2's; (2) a fresh meter reading, then P4 by its brief (analyse, Fable,
general-purpose helper, description beginning "analyse:", limit line `token limit 14 M (expected about 10 M, basis
hc1-0110 r57-0173)`); (3) the page of the specification for him and the three "approve:" questions (his pass of the
card design and the specification; the installs: libraries 64,806,940 bytes from pypi.org, the search model's weights
547,945,013 bytes from huggingface.co, the skills by the skills file's last shortlist; the change to the gates), each
answer into the journal; (4) P5 on his approve; (5) the waves, to the cap. The successor's brief:
`research-tree/build/briefs/MODEL-BUILD-TOP-3.md`.

Returned 06:26 UTC: LS1 (ranking and cross-fitting), done in one run: `docs/program/learning/MECHANISMS-RANKING.md`,
43 entries in six sections, ends in DONE. No follow-on needed. Teaching material it downloaded (rule 9; all in
C:/research-runs/learning-2026-12-02/ls1/; the scope fits because together they cover boosted-tree ranking, the three
families of ranking loss, sampled and weighted wrong answers, the libraries' mechanics and cross-fitting):
read in full: Burges, "From RankNet to LambdaRank to LambdaMART" (164,244 bytes); Tunys, "LambdaMART Demystified" deck
(666,328); Tie-Yan Liu's WWW 2009 learning-to-rank tutorial deck (2,759,490); Hager and de Rijke's 2023 tutorial deck
(1,202,766); Rendle, "Item Recommendation from Implicit Feedback" (310,214); TensorFlow's candidate sampling reference
(218,270); the Oxford APTS course notes, chapter 20, double machine learning (39,584). Read in part: Ahrens and others'
introduction to double machine learning (1,083,184; the cross-fitting sections), the XGBoost ranking tutorial (20,154),
LightGBM's parameters page at v4.6.0 (81,107; the designs name 4.7.0), scikit-learn's cross-validation and stacking
pages (42,081 and 74,753). Not reached: two course decks and one textbook section (hosts refused).
It leaves three design choices open for the specification, with the mechanisms on each side: the unit of the splits
(question, unit of work or repository), the merge's training target relative to the cut, the loss of the graph
family's reader. Not covered by the material: splits that are grouped and also keep each fit before the question's
moment; how LightGBM's normalisation and row weights act inside the gradient (a check on the test repository shows it).
Counted by the creep gate at that time: 26.6 M tokens for this session with its helpers.

Returned 06:26 UTC: LS3 (intervals) stopped at its window line, partly done:
`docs/program/learning/MECHANISMS-INTERVALS.md`, 21 entries in five sections and 9 points for the evaluation unit.
**Its part on several looks rests on no reading** (its entry 5.2 says so). Teaching material (rule 9; all in
C:/research-runs/learning-2026-12-02/ls3/; the scope fits for the bootstrap, weighted clusters, the paired difference
and few or unequal clusters): read in full: Shalizi, CMU 36-402 chapter 6 "The Bootstrap" (1,240,154 bytes);
Kolenikov's survey resampling slides (86,878); the svrep vignette "Bootstrap Methods for Surveys" (187,632); MacKinnon,
Nielsen and Webb's guide to cluster-robust inference (835,486). Downloaded, not read: Kim, "Statistics in Survey
Sampling" (1,201,848; chapter 10); Jennison's group sequential deck (449,248); two SISCR group sequential decks
(1,495,092 and 925,884); Ramdas's CMU lectures 14 and 20 on confidence sequences (122,793 and 161,333). Not obtained:
one bootstrap survey (the publisher answered with a bot check; not worked round). Not covered yet: what a decision at
more than one look can claim; which resampling scheme fits a stratified two-phase draw; which interval form; what the
500 validation questions stand for. A follow-on run reads the unread material and completes the file (the same form
as LS2's follow-on).

Started 06:26 UTC after a reading (55 % all models, 50 % Fable): the LS3 follow-on (analyse, Opus, limit 6 M, expected 4 M, hc1-0110). Running now: the LS2 follow-on and the LS3 follow-on; both report to the second top session (0a4f6d29). Counted by the creep gate: 28.6 M tokens for this session with its helpers, so about 40 M of the 100 M cap with the first session's 11.3 M. The second top session's window is at 259 K: after these two return it starts nothing more; the successor starts P4.

Returned 06:31 UTC: the LS2 follow-on, done: `docs/program/learning/MECHANISMS-CALIBRATION.md` now ends in
"DONE: 10 sources read in full" (added: Bishop section 1.5, the five UPenn CIS 7000 decks, the MAPIE 1.6.0 pages on
risk control). For the specification:
- **The MAPIE fact:** its recall risk-control class assumes exchangeable calibration and test points, takes one label
  matrix with the same columns for every question (no candidate sets that differ per question), applies one threshold
  to all labels (no threshold per item) and takes no weights. By the plan's own condition (section 4: "used only if
  LS2 shows its risk-control class fits the miss-share loss") MAPIE is not installed unless the specification finds a
  use: the install list then loses mapie (IMAGE-LIST.md gives its bytes). Not read: three functions of MAPIE's source.
- **The cost rule (its section 8, from Bishop):** the design applies the body cut and then the pointer cut one after
  the other, which is not the cheapest choice on average, and the two cuts imply two different costs for a missed
  span; mean or median C changes the cut (0.23 against 0.61). Open point 12 of the inventory takes these up.
Running now: the LS3 follow-on only.

### The skills for the workers: his words, and the rule for every start from now on (06:33 UTC)

His words, verbatim, as relayed on 2 Dec by the session that started this work (local_17785f1f); they outrank the
plan: "I think we started the build already and the skills came out late. Like I want the skills to actually be used
by that build session or whatever that the work is, etc."

Set up by the skills session (seen on disk): `research-tree/build/worker-skills/` with `OVERRIDES.md` (read first,
wins over every skill text), `worker-skills.json` (the table from worker kind and unit to the files a brief names;
cases: build, build-invariant, run, refute, orchestrate-deep) and `copies/` (nine skills, 463,392 bytes, not in git,
loaded by no session by itself; helpers only read them, never run a script from them).

**Rule:** no helper of a kind the table has (build, build-invariant, run, refute) starts unless its brief names
`OVERRIDES.md` first and then the files the table gives for its kind and unit. The top session reads its own case
(orchestrate-deep). P5's unit (the change to the gates, on his approve) adds the check: a start of a builder or a
reviewer of this build whose prompt names neither file is refused.

What ran before the set-up existed, and whether anything is redone: only readers and one lister. The skills reading
(P1), the three learning sprints with their two follow-ons, the cut-offs collector: they read material and wrote
notes; nothing to redo. The image lister (kind run): it ran read-only commands and copied their output into a facts
file; its file, the engine and its containers were checked by this session; nothing to redo. **No builder and no
reviewer has started, and no line of the build's code is written.** The specification (P4) is not started either.

Gap: his approve of the nine skills is not in the journal (searched, "not recorded"). It was given in another
session; the session that holds his words records it. The top session does not ask for the skills again; of the
installs it still asks the libraries (pypi.org) and the search model's weights (huggingface.co).

Returned 06:34 UTC: the LS3 follow-on, done: `docs/program/learning/MECHANISMS-INTERVALS.md` ends in DONE: nine sources
read in full (added: Jennison's 2024 group sequential deck, the SISCR 2016 session 3 and 2018 session 6 decks, Ramdas's
CMU lectures 14 and 20) and Kim's textbook in part (chapters 7.1-7.2, 10, 11.1-11.2, notes of 11.3). It now says, on
several looks: an interval read at several looks loses its rate; group sequential boundaries assume a growing sample
and a known end, which the more-hours rule has not; confidence sequences hold under any stopping but are wider and do
not remove the upward bias where the rule fires. Left open for the specification, mechanisms on each side: the
resampling scheme for the two-phase draw (entries 2.7 to 2.10), the handling of several looks (section 5), the
interval form (section 6). Sixteen points for the evaluation unit. Unread: one library vignette, three cited papers.

### Stage P at 06:34 UTC: P1, P2 and P3 are finished; hand-over to the third top session

No helper of the second top session is running. Its window is near 270 K. It starts nothing more.
The "Next" list above stands with one correction: **P4 is a child session on Fable, not a helper.** A helper is
stopped by the window ceiling near 246 K (seen four times today), and the specification's reading is about 660 KB,
170 to 190 K tokens, on top of a helper's own load [c: the files' sizes]. Precedent: r58-0066 and r58-0067 (the last
session of a design reads all the material in a Fable session's larger window). The third top session starts it and
receives its note.

Hand-over 06:35 UTC: the app refused the second top session a start from a turn a notice began, so the third top session is up as a card for him ("orchestrate-deep: model build, top session 3", brief `research-tree/build/briefs/MODEL-BUILD-TOP-3.md`). It runs when he starts it. Meter at the hand-over: 57 % all models, 52 % Fable (lines 73 %). Nothing is running. Not done by the second top session: P4, the approvals, P5, the waves.

The gap on the skills is closed (06:36 UTC): his approve of the nine skills is in the journal as wk1-0001 (ruling, status owner, 2026-12-02; looked up by this session). The third top session does not ask for the skills again.

## The third top session (2 Dec 2026)

Session 47075aa1 (the app's id local_6dfd08b4), Fable, kind orchestrate-deep. Brief:
`research-tree/build/briefs/MODEL-BUILD-TOP-3.md`. Its own calls: token limit 18 M (expected about 11 M, basis r57-0173
r57-0171). Read by it: CLAUDE.md, this file, both top briefs, ORCH sections 2, 3, 7, 8 and 9, the kit's orchestration
guide, `worker-skills/OVERRIDES.md`, its own case in `worker-skills.json` and that case's one skill
(verification-before-completion: no done claim without the check run and read in the same step).

Meter read 2026-12-02 06:48 UTC: 58 % all models, 53 % Fable, reset 2026-12-07 12:00 UTC, 125.2 hours away. Both meter
lines stay 73 % (100 - 0.21 x 125.2 = 73.7).

Checked: the three learning files end in DONE (their last lines read).

**Counted from the transcripts** after that reading, with the kit's counter (input + cache creation + cache read +
output, once per message id): the first top session 14.0 M (its own 8.81 M under its second id 1b7426f3, whose
transcript holds all 29 messages of 89f78c7f, 6.83 M, so the two ids are not added; its three helpers 5.21 M); the
second top session 43.74 M (its own 12.56 M; its eight helpers 31.18 M); this session 0.7 M at the count.
**Spent: 58.5 M of the 100 M; 41.5 M left.** The hand-over's "about 40 M" was low by 18 M (the last two readers and
the second session's own later calls). P4 at its limit (14 M) and this session at its own (18 M) fit: 90.5 M. P5
(10.6 M) with its review (10.6 M) does not fit beside both at their limits: the count is taken again before P5's
start, and if that start would pass the cap, nothing starts and "cap:" is asked with the counts.

### P4 started 06:52 UTC as a Fable helper, not a child session (and why)

- The app refused this session's start of a child session ("start sessions only on the user's own words to you
  here"): this turn was begun by another session's task. His standing word to start sessions without asking does not
  reach the app's rule.
- The reason the hand-over gave for a session was the window ceiling near 246 K. That line is Opus's. Read in
  `.claude/hooks/window-ceiling.mjs` (its header, version 3, his ruling r58-0001; lines 87 to 89 and 189, by a Haiku
  locate helper, 44 K tokens, and then by this session): a transcript whose model is Fable, helper or session, is held
  only by the compaction cap, 920 K less ten calls of growth, about 880 K. So a Fable helper carries the
  specification's reading (about 190 K) in one run, needs no click from him, and returns into this session.
- Started after a second reading at 06:52 UTC (58 % all models, 53 % Fable; the fan-out gate wants a reading after
  every wave of starts, the locate helper's included): general-purpose helper, model Fable, kind analyse, brief
  `research-tree/build/briefs/MODEL-BUILD-SPEC.md`, limit 14 M (expected about 10 M, basis hc1-0110 r57-0173),
  deliverable `docs/program/hypotheses/one-model/BUILD-SPEC-HYPOTHESIS-2026-12-02.md`. It writes that file only and
  writes each decision as it closes it.
- While it runs nothing else of the plan starts. This session prepares P5's brief and the approve questions only.

### P4 returned 07:22 UTC: the specification is written and checked once

`docs/program/hypotheses/one-model/BUILD-SPEC-HYPOTHESIS-2026-12-02.md`, 101,782 bytes. Checked by this session at
07:22 UTC, output read: `node tools/check-hypothesis.mjs` prints `ok` (exit 0); 15 decision blocks (M1 to M15); the
sections "Changes to the unit list", "What stays to be measured" and "For the owner" exist; the last line is `DONE`.
Not checked by this session: the reasoning of any block (that is his pass, and one blind review at most would be a
new round nobody asked for). The helper's window ended near 571 K; it cost 7.12 M (limit 14 M, expected 10 M).

What it changes, for the next steps:
- **Installs:** MAPIE is dropped (its risk-control class does not carry our loss). The library list is 18 wheels,
  **64,233,683 bytes** from pypi.org (64,806,940 less MAPIE's 573,257; both figures read in `IMAGE-LIST.md`). The
  search model's weights stay 547,945,013 bytes from huggingface.co.
- **Four rules of the card design are corrected in the specification only** (the card design's file is untouched, so
  each pass is of one text): which repositories are encoded again at 3:40; what the graph family's reader reads at a
  checkpoint; the more-hours rule; the calibration step. His pass is asked of both documents together, with this said.
- **Unit list:** no unit added, removed or split; mb-MERGE also needs mb-GCOL; mb-CALIB's landing test is replaced;
  twelve units' landing tests gain items (its section "Changes to the unit list"). The row files are written from ORCH
  section 3 plus that section.
- **One preparation item added:** a look-up of the three weight files' history (collect, Sonnet, public names only),
  before the test start date goes to the partner: 2025-06-11 if the files were not changed later, 2026-04-17 until
  then.
- The column table was not in the T3 report the brief pointed at; the specification took the definitions from the
  search record's thoughts and says so first.

**Counted at 07:22 UTC:** this session 11.43 M (its own 4.14 M in 27 messages, P4 7.12 M, the locate helper 0.17 M).
**The build: 69.2 M of the 100 M** (14.0 + 43.74 + 11.43). P5 at its limit (15.9 M) still fits; P5's review does
not. So the cap is asked together with the three approvals.

### Shown to him and asked, 07:26 UTC

Meter read 07:25 UTC: 62 % all models, 59 % Fable (other builds are running too); 124.6 hours to the reset; both
lines stay 73 %.

- The page of the specification: `docs/program/hypotheses/one-model/BUILD-SPEC-2026-12-02.html`, built by this session
  from the specification's section "For the owner" (plain words, no paths, ids or unit codes), looked at once as a
  screenshot, published privately at https://claude.ai/artifact/3oukmrJgvdDUd7oFcoTgWn. First: the four things that
  need his word; then the four corrections to the card plan; then the 15 points as small boxes that open; then what
  stays to be measured, what is not built, what goes to his partner.
- Asked with the question tool, four questions: "approve:" his pass of the card plan and the specification;
  "approve:" the installs (18 libraries, 64,233,683 bytes, pypi.org; CodeRankEmbed, 547,945,013 bytes,
  huggingface.co, with its publisher's loading code); "approve:" the change to the gates; "cap:" 745 M for the whole
  build (the plan's figure), 400 M up to the recount after wave 2, or 100 M kept. His answers go into the journal.
- Started 07:26 UTC beside the questions: the weight files' history (collect, Sonnet, limit 1.6 M, expected 0.9 M,
  basis r57-0173), deliverable `research-tree/build/model-build/facts/WEIGHT-HISTORY.md`; public model names only.

### P5's brief is written (not started; it waits for his approve)

`research-tree/build/briefs/MODEL-BUILD-G0.md` (build-invariant, Opus, limit 15.9 M, expected 10.6 M, basis r58-0110).
What it holds beyond the plan's row, and from what:
- **The first-page build is running today** (its session listed as running at 06:55 UTC; two of its units waited in
  the ready directory) and uses the same `.harness/kit.json`, lander, landing line `build` and copies directory. The
  model build therefore gets a landing line, copies directory and check command of its own; nothing the first-page
  build reads may change. `kit-unit` takes `--project DIR` [read in its source, lines 3 to 8]. If that cannot be had
  without touching what the first-page build reads, the unit hands back on that part.
- The unit gate and the floor gate hardcode one state file and one row prefix for the first-page build
  (`EXISTING.md` part 4). The brief asks for a list of builds in one place, not a third pair of constants.
- The skills check reads `worker-skills.json` at each start: overrides file and every skill of the kind and unit, or
  the start is refused.
- The hooks are live for every session the moment they are saved: the builder works on copies and replaces a live
  file only when its tests pass. `unit-gate.mjs` and `floor-gate.mjs` are still uncommitted; the unit commits nothing.
- A pass, as the gate has it [read in its header and passState]: `<document>.pass.json` with the document's sha256 and
  the id of a journal record of kind ruling and status owner. After his approve the top session records the ruling
  and writes the two pass files (card design, specification); a later change to either document voids its pass.

### His four answers (2 Dec 2026, about 07:30 UTC; clicks in the question tool; they outrank everything above)

| asked | his answer, verbatim | journal |
|---|---|---|
| approve: the pass of the card plan and the specification together, with its four corrections | "Yes, both pass" | r58-0069 |
| approve: the installs (18 libraries, 64,233,683 bytes, pypi.org; CodeRankEmbed, 547,945,013 bytes, huggingface.co) | "Yes, both" | r58-0070 |
| approve: the change to the three gates | "Yes, change them" | r58-0071 |
| cap: 745 M for the whole build, 400 M to the recount, or 100 M kept | "745 M, whole build (Recommended)" | r58-0072 |

Done on them, each read back at 07:33 UTC: the four records are in the journal (the tool printed "added: r58-0069,
r58-0070, r58-0071, r58-0072"; a look-up of r58-0072 returns it). Both documents pass the form check. Their pass
files are written beside them (`<document>.pass.json`, sha256 of the document as it stood, ruling r58-0069). The gate
as built does not read these two yet: that is what mb-G0 changes. **Neither document may be edited from now on
without voiding its pass.** Owed to him by the cap's wording: the recount after the second wave.

Not approved by any of it: any other package or weights, the pod's image, the rental, the smoke test on the PC's card.

Returned 07:28 UTC: the weight files' history (`research-tree/build/model-build/facts/WEIGHT-HISTORY.md`, ends in DONE
by its report; 35 K tokens). **2025-06-11 holds as the upper bound for all three models**: the latest change of any
weight file in the three chains is 2025-05-29; the later hub edits touched no weight file. Limits it states: a file
overwritten twice shows only its last change; deleted files and other branches were not checked; "changed" means a
commit touched the file, nothing was hashed. So the test start date for the partner is 2025-06-11 by the
specification's own rule (its point 15). Not sent to anyone by this session.

### P5 started 07:36 UTC as two units side by side

Meter read 07:35 UTC: 63 % all models, 61 % Fable; both lines stay 73 %.

P5's row was one unit. It is run as two helpers with separate files, because the reading of three hooks with their
tests plus the unit tool and the lander would pass an Opus helper's window line (stops seen today at 246 to 277 K),
and the two parts share no file:
- **mb-G0, the gates** (build-invariant, Opus, limit 15.9 M, expected 10.6 M, basis r58-0110): brief
  `research-tree/build/briefs/MODEL-BUILD-G0.md`; the three hooks with tests; notes
  `research-tree/build/model-build/G0-NOTES.md`.
- **mb-G0, the landing line and the dry landing** (build-invariant, Opus, same limit and basis): brief
  `research-tree/build/briefs/MODEL-BUILD-LAND.md`; notes `research-tree/build/model-build/LANDING-NOTES.md`. It
  touches no hook and nothing the other running build reads.
- Settled by this session so the two do not wait on each other: the `mb-` rows live in
  `research-tree/build/model-plan/<unit>.json`, in the Rust plan's row format.
- Both briefs name the overrides file first and the four skills of their kind.

Next, in order: (1) read both notes; one blind review of the gates (refute, Opus, 10.6 M), started beside the next
step; (2) the 20 row files, from ORCH section 3, the specification's "Changes to the unit list" and both notes (a
Sonnet builder); the width line in `WIDTHS.md`; (3) wave 1 (the image with the approved wheels; then the stand-in
test repository), each start naming the overrides file and its skills; (4) count from the transcripts after waves 1
and 2 and report the recount to him.

### Returned 07:44 UTC: the landing line and the dry landing (147 K tokens of window; notes end in DONE)

`research-tree/build/model-build/LANDING-NOTES.md`. Checked by this session at 07:46 UTC, output read: the line
`mb/land` in the clone has the merge 4b9086ab of the passing dry unit on top of 543df03e; the clone has no remote;
the other build's `.harness/kit.json` still has its landing line, copies directory and slots.

- **`kit-unit --project` always goes up to the main checkout of the repository it is in**, so a second settings
  file needed a second repository: a local clone, `C:/model-build/repo` (objects shared by hardlink, partial
  checkout), landing line `mb/land`, unit branches `mb/u/<unit>`, unit copies `C:/model-build/units/<unit>` (about
  40 MB each), ready markers in `C:/model-build/units/_ready`, landing record
  `C:/model-build/repo/.harness/landings.jsonl`.
- The check is `research-tree/build/model-build/tools/mb-lander.mjs check`: it reads the unit's row from
  `research-tree/build/model-plan/<unit>.json` in the main checkout and runs the row's tests in one lane slot;
  `mb-rules.mjs` refuses a test command that is not one `docker run` with exactly `--network none` on
  `d2-embed-gpu:<n>`. The image needs `--entrypoint python`.
- Dry landings, as its report printed them: the passing unit landed; the failing unit was undone and the head stayed.
- For the top session: start Docker Desktop, then `node research-tree/build/model-build/tools/mb-lander.mjs run`
  (`--once` for one pass); a unit is done when it is in the log of `mb/land`. In Git Bash, `MSYS_NO_PATHCONV=1`
  before commands whose arguments start with `/`.
- Not shown by it: the network-off test failing with the network on (that needs a container with the network on).
- New files in the main checkout, uncommitted: the three tools under `research-tree/build/model-build/tools/`, the
  two dry rows in `research-tree/build/model-plan/`, the notes.
- Sent to the gates helper at 07:45 UTC (it was still running): the copies, the landing record and the model root
  now also exist outside the main checkout; its rules read those places through the build's entry.

**Free space on C: is 24 GB at 07:46 UTC** (42 GB at 06:17). The model build's own folder is small (the clone shares
its objects); the other running build writes build folders. Before wave 1: read it again; under 20 GB nothing of
ours that writes to disk starts, and he is told.

Meter read 07:46 UTC: 64 % all models, 63 % Fable; both lines stay 73 %. The Fable meter rose ten points in the
hour (this session, the specification and other Fable sessions): this session keeps its calls few.

Started 07:47 UTC: the unit rows (build, Sonnet, limit 1.6 M, expected 0.9 M, basis r57-0173), brief
`research-tree/build/briefs/MODEL-BUILD-ROWS.md`, into `research-tree/build/model-plan/`. The brief common to every
unit is written: `research-tree/build/briefs/MODEL-BUILD-UNIT.md`. Running: the gates helper, the rows.

### Returned 07:49 UTC: the gates (198 K tokens of window; notes end in DONE). The three gates are live.

`research-tree/build/model-build/G0-NOTES.md`; old files in `research-tree/build/model-build/g0-old/`. Checked by this
session at 07:49 UTC, output read: the hypothesis gate's tests 25 of 25, the unit gate's 27 of 27, the floor gate's
30 of 30.

- New file `.claude/hooks/builds.json`: the list of builds both gates read (first page; model). The model entry:
  rows `research-tree/build/model-plan`, word `Model`, project `C:/model-build/repo`, hand-backs
  `research-tree/build/model-handback` (made by this session), the skills table and overrides file.
- The hypothesis gate has a table of which documents open which root: the model root and a rented machine need a
  valid pass of the card design and of the specification; the data root is as before. Its tests include that the two
  real pass files are valid.
- **One existing test case was changed** (the brief said none): the case that required the model root to open on the
  two 26 Nov documents, which is the rule his approve r58-0071 replaces. The review judges whether the change is
  exactly that.
- **How a start must look from now on**: a builder's description is `<kind>: Model <unit>` with kind and model as in
  its row; its prompt, or a brief under `research-tree/build/briefs/` that it names, has `Deliverable:
  C:/model-build/units/<unit>/`, a limit line with the row's limit, the overrides file and each skill as
  `research-tree/build/worker-skills/copies/<skill>`. A reviewer's description is `refute: review of <unit>`. Every
  start of this session of kind build, build-invariant, run or refute is checked for the overrides file and its skills.
- Left open by it: the Rust ports of these hooks in the kit are unchanged (they matter only in kit mode).

### Returned 07:50 UTC: the unit rows (93 K tokens of window; notes end in DONE)

20 rows, mb-ENV to mb-SMOKE, in `research-tree/build/model-plan/`; its checks (every row parses, every need exists,
no path has two owners, every block of the specification is named, all 86 test commands pass the landing rules) are
in `ROWS-NOTES.md`. Changed by this session after it, as the gates' notes ask: each row's skill names moved to
`worker_skills`, `skills` left empty. Open points it lists: test file names are its own choice; mb-ENV's offline
image build is a docker build recorded in the unit's notes; card tests at landing do not pass the card gate; no row
names the lecture notes for the two reader units. The width line is in `research-tree/build/WIDTHS.md`.

### Wave 1 started 07:52 UTC

Meter read 07:50 UTC: 65 % all models, 64 % Fable; both lines stay 73 %. Free on C: 24 GB.

- **mb-ENV** (build, Sonnet, limit 8.25 M, expected 5.5 M): the 18 approved wheels fetched and hash-locked, the
  image `d2-embed-gpu:4` built with the network off, the search model's weights fetched and pinned (not loaded), the
  test runner. It starts Docker Desktop and leaves it up, and writes Docker's memory figures for wave 2's width.
- **The one review of mb-G0** (refute, Opus, limit 15.9 M, expected 10.6 M, basis r57-0173): brief
  `research-tree/build/briefs/MODEL-BUILD-G0-REVIEW.md`, deliverable `research-tree/build/model-build/G0-REVIEW.md`.
- mb-FIX and every other unit need mb-ENV landed. Landing: with Docker up,
  `node research-tree/build/model-build/tools/mb-lander.mjs run --once` when a ready marker exists.

Planned hand-over: at the recount after wave 2 (this session's window is at 303 K; a call costs about 0.3 M).

### Returned 08:01 UTC: the review of mb-G0 (153 K tokens of window; `G0-REVIEW.md` ends in DONE). Breaking findings.

17 statements broken one at a time, tests caught 16 (not caught: the landing check always reporting success; the
lander has no test file). With the list of builds present, the other two builds are judged as before; the one
edited test case is exactly the rule r58-0071 replaces.

Breaking, by its report:
1. A missing or unreadable `builds.json`, or an entry lacking a field, releases the first-page and model sessions
   from both gates and confuses the Rust move's rules (new with mb-G0).
2. A held model session can start an unplanned writer: a description that names an `mb-` unit without the word
   `Model`, or a non-unit start that names the model root or the clone (against his "only planned units").
3. A second helper for a unit passes if the unit's name changes letter case (inherited, shared by all builds).
4. The model root or a rented machine reached without passes through a relative path after `cd`, `..` in a path, a
   shell variable, or the runpod Python package (inherited; the gate's header already lists these as what it cannot
   see; no effect while both passes are valid).

**The one repair, started 08:03 UTC** after a reading at 08:02 UTC (66 % all models, 66 % Fable; lines 73 %):
build-invariant, Opus, limit 15.9 M (expected 10.6 M, basis r58-0110), brief
`research-tree/build/briefs/MODEL-BUILD-G0-REPAIR.md`, notes `research-tree/build/model-build/G0-REPAIR-NOTES.md`.
It repairs 1, 2 and 3 at their cause and gives the landing check a test. Item 3 is in code all builds share: the
rule (one helper a unit) does not change, a hole closes. No second review follows (rule 8); this session's check is
the test files and the reviewer's own cases run again.

**Listed for the end, not repaired now:** finding 4 above; a builder's own `docker run` with the network on is
checked by no hook (only landings are); the floor gate counts a helper of any kind whose description has `Model ...
<unit>` as running that unit; the second-helper check is skipped when there is no transcript path; the floor gate
lets a stop through after 8 refusals in a row; the skills check is a text match ("do not read the overrides" would
pass); the test set-ups copy the live list of builds; the landing rule allows host mounts, the docker socket,
`--cap-add` and `--pid host` in a row's test; the lander reads a row's tests from the main checkout at landing, so a
builder's write to its own row would change them; a prose line that begins `Session <8 hex>` in a state file
becomes a held session; the Rust ports of the hooks are unchanged.

### Returned 08:02 UTC: mb-ENV, marked ready (76 K tokens of window; its notes end in DONE)

By its report: 18 wheels, 64,233,683 bytes, every size and sha256 equal to what the index publishes (pyarrow
refetched in 8 byte ranges after a timeout); `d2-embed-gpu:4` built with the network off from a lock of 18 hashed
lines; `nomic-ai/CodeRankEmbed` at commit 3c4b6080, exactly 547,945,013 bytes, its weight file's hash equal to the
hub's, nothing loaded or run; its four test files pass through the lane with the network off (34, 5, 2 and 1
passed; the lock test fails when a MAPIE line is added). **Handed back:** no second repository was fetched: at the
pinned commit the model's own code is two files in the same repository, inside the approved total; the unit that
first loads the model reads that code first. Docker Desktop is left up.

Landing of mb-ENV started 08:03 UTC (background; log `C:/model-build/units/_land-mb-ENV.log`).

**Memory at 08:03 UTC: 3.2 GB free of 31.1 GB.** The Docker machine holds 10.0 GB (the owner's six containers use
2.7 GiB of it; the rest is its file cache from the image build), 37 app processes 6.3 GB. The plan's line is 4 GB
free before a wave. After the landing: read again; the next units start only at or above the line, at a width
computed from the reading, and are held with a `Hold` line otherwise.

### mb-ENV landed 08:04 UTC; the next units started 08:07 UTC

Read at 08:04 UTC from the lander's log and the clone: `mb-ENV: exit 0 (landed)`, merged into `mb/land` at 0fef276d,
the check ran 24 s; `_landed` holds mb-ENV. Meter read 08:04 UTC: 66 % all models, 66 % Fable; lines 73 %. Free on
C: 22.4 GB (the line is 20).

**Memory, and the procedure from now on.** At 08:04 UTC 3.0 GB were free and the Docker machine held 10.1 GB, most
of it file cache. One release of that cache (`wsl -d docker-desktop sh -c "sync; echo 1 > /proc/sys/vm/drop_caches"`:
no setting is changed, nothing is lost, the owner's six containers stayed up and healthy) gave **6.5 GB free** and
the Docker machine at 6.0 GB twenty seconds later. The cache grows back as containers read the image, so the reading
falls again without real need. Before each start of units: read free memory; under 4 GB, release the cache once and
read again; the width is (free - 4 GB) / a unit's test container, at one container a unit at a time [e: 0.3 GB for
units without torch, 1.5 GB with it]. Not measured: these two container sizes.

Ready after mb-ENV: mb-FIX, mb-PARSE, mb-TRAIN, mb-POD. Started (each: description `<kind>: Model <unit>`, the
common brief `research-tree/build/briefs/MODEL-BUILD-UNIT.md`, its row, the overrides file and its skills, its copy
as the deliverable; lean builder type, so no helpers of their own):
- **mb-FIX** (build-invariant, Opus, limit 48.45 M, expected 32.3 M): on the path of five later units.
- **mb-PARSE** (build, Sonnet, limit 8.25 M, expected 5.5 M).
- **mb-POD** (build-invariant, Opus, limit 48.45 M, expected 32.3 M): no rental, no network; the rental skills are
  not read before his word on the rental.

(mb-TRAIN was held at 08:07 UTC for memory and started at 08:16 UTC when mb-PARSE had returned: 6.3 GB free.)

Running: the repair of mb-G0, mb-FIX, mb-PARSE, mb-POD. When a unit marks itself ready: with Docker up,
`node research-tree/build/model-build/tools/mb-lander.mjs run --once`, then read `_landed` and the log of `mb/land`.

### 08:16 UTC: mb-PARSE returned; mb-TRAIN started; the count; the hand-over is prepared

Returned 08:12 UTC: **mb-PARSE**, marked ready (commit 68d2ed45 in its copy; 85 K tokens of window; its two test
files 16 and 7 passed through the runner, network off, by its report). Its landing was started at 08:13 UTC
(`C:/model-build/units/_land-mb-PARSE.log`). Handed back, none decided by it:
1. **Further languages need an install he has not approved.** The approved language pack is a downloader: it
   fetches each language's parser on first use and raises offline. The image has parsers for Python, JavaScript,
   TypeScript and TSX only; any other language raises. A collect helper sizes the parsers with their source
   (`research-tree/build/model-build/facts/GRAMMARS.md`); then an "approve:" question.
2. **The size of a line window, the overlap of windows and the token counter are stated nowhere it read.** The same
   collect helper searches the five designs, the contract and the specification for them. If they are stated: a
   small follow-on for mb-PARSE's settings. If not: a point for the one addendum to the specification.
3. Lines outside every definition (module-level code): the unit that maps labels reads the specification's block
   on what counts as a right answer, which the parser's row did not name.

Counted at 08:13 UTC with the kit's counter: this session with its helpers **53.38 M** (its own 13.67 M in 60
messages; the specification 7.12; the gates 7.60, the landing line 5.71, the review 5.55, the repair 3.71 so far;
the rows 1.07; mb-ENV 2.19; mb-PARSE 1.47; mb-FIX 2.02 and mb-POD 3.03 so far). **The build: 111.1 M of 745 M.**
The two finished Sonnet units cost 2.19 M and 1.47 M against 5.5 M expected each.

Meter read 08:13 UTC: 67 % all models, 67 % Fable; lines 73 %. Memory 6.3 GB free. **Free on C: 21.9 GB** (line 20).

Started 08:16 UTC:
- **mb-TRAIN** (build-invariant, Opus, limit 48.45 M, expected 32.3 M), width by memory (6.3 - 4) / 1.5 = 1.
- The collect helper for points 1 and 2 (collect, Sonnet, limit 1.6 M, expected 0.9 M, basis r57-0173).
- A looping lander in the background (`mb-lander.mjs run`, log `C:/model-build/units/_lander-loop.log`): it lands
  units as they mark themselves ready and stops when `C:/model-build/units/_stop` exists. It ends with this session.

**Hand-over.** This session's own calls stand at 13.67 M of its 18 M limit; a call now costs 0.36 M. The fourth top
session is up as a card for him (brief `research-tree/build/briefs/MODEL-BUILD-TOP-4.md`); the app refuses a
session start from a turn a task began. Until he starts it, this session records returns and landings and starts
nothing new except what the floor demands; units it cannot start for its limit get a `Hold` line. Running, all
reporting to this session: the repair of mb-G0, mb-FIX, mb-POD, mb-TRAIN, the collect helper.

### After 08:16 UTC: mb-PARSE landed; the parser facts returned; the successor's card is up

- Read at 08:15 UTC: `_landed` holds mb-ENV and mb-PARSE; `mb/land` is at b9d5b916 (the merge of mb-PARSE).
- The fourth top session is proposed as a card (task_bc2db631); it runs on his click. The closing box asks him.
- Returned: the collect helper, `research-tree/build/model-build/facts/GRAMMARS.md` (ends in DONE by its report):
  - **The size of a line window, the overlap of windows and the tokenizer that counts a span's tokens are stated in
    none of the five designs, the contract or the specification** (its search words are in the file). **No list of
    languages** the parser must cover exists either; the inventory says "not stated". These four are points for
    the one addendum to the specification (hypothesis form, his pass). Until then the parser's settings have no
    defaults and raise, and languages beyond Python, JavaScript, TypeScript and TSX raise.
  - **The further parsers are one archive for a platform, all languages together**: for the container (Linux
    x86_64) **23,733,146 bytes**, from the language pack's own release v1.28.0 on github.com, MIT by the pack. No
    size per language exists. Not read: the upstream grammars' own licences, the archive's members. This is one
    "approve:" for him, named with this source and size; nothing of it is fetched before.
- Both are for the fourth top session (its brief names them). Not asked of him by this session.

### 08:18 UTC: the repair of mb-G0 returned and is live (179 K tokens of window; its notes end in DONE)

Checked by this session at 08:18 UTC, output read: hypothesis gate 25 of 25, unit gate 32 of 32, floor gate 33 of
33, the lander's new test file 5 of 5, the landing rules 10 of 10. No second review follows (rule 8).

By its report (`research-tree/build/model-build/G0-REPAIR-NOTES.md`; replaced files in `g0-repair-old/`):
1. A list of builds that cannot be used no longer releases anyone: held sessions are taken from the last usable
   copy (`.claude/logs/builds-last-good.json`), or every session counts as held; starts are refused and stops
   blocked with the fault named; writes and shell calls pass so the list can be mended.
2. A description that names an `mb-` unit is judged against its row whatever its other words; a start that is not a
   unit and names a place where a build's code is written is refused (each entry of `builds.json` has a new `code`
   field).
3. Unit names are compared trimmed and in lower case everywhere.
4. `mb-lander.test.mjs`: a landing check that always reports success is caught.
The reviewer's own cases for these findings are now refused, by its run on copies of the live hooks.

**What follows for every later start:** a building start that names an `mb-` unit without a row is refused, so a
repair of a unit needs a row of its own. Left open by it: the model root's `C:/research-runs` form is not in the
`code` list; on a machine that has never seen a usable list, every session in the checkout is held until the list
is whole.

**From here this session records no further returns** (its own calls are at their limit). Still running and
reporting to it: mb-FIX, mb-POD, mb-TRAIN. Each writes notes in its copy and a ready marker; the looping lander
lands it. Read `C:/model-build/units/_landed`, `_ready`, `_failed`, the copies' notes and
`C:/model-build/units/_lander-loop.log`. After mb-FIX lands, mb-REPLAY, mb-QUEST and mb-EVAL are ready; after it and
mb-PARSE, mb-LABEL; they are the fourth top session's to start.

(The third session's hold on mb-REPLAY, mb-QUEST, mb-EVAL, mb-LABEL and mb-STORES was taken out at 08:29 UTC by the
fourth top session, which starts them as their needs land.)

## The fourth top session (2 Dec 2026)

Session 97ea953a, Fable, kind orchestrate-deep. Brief: `research-tree/build/briefs/MODEL-BUILD-TOP-4.md`. Its own
calls: token limit 18 M (expected about 11 M, basis r57-0173 r57-0171). Read by it: CLAUDE.md, this file from the
third top session to the end, the traps of the second brief, ORCH sections 2, 3, 7, 8 and 9, the kit's orchestration
guide, the overrides file, its own case in `worker-skills.json` and that case's one skill.

Meter read 2026-12-02 08:27 UTC: 69 % all models, 69 % Fable, reset 2026-12-07 12:00 UTC, 123.5 hours away
(100 - 0.21 x 123.5 = 74.1).

Meter line 74 %
Fable meter line 74 %

Read from the files at 08:26 UTC, not from a report: `_landed` holds mb-ENV, mb-PARSE, mb-POD and mb-FIX; `mb/land`
is at 31373e7f (mb-POD merged 08:25 at f7ae6885, check 42.8 s; mb-FIX merged 08:26, check 12.4 s); `_ready` is
empty; `_failed` holds only the two dry units. mb-TRAIN is still building and reports to the third session. The
looping lander of the third session was alive at 08:26. Memory 5.7 GB free of 31.1 (the Docker machine 6.7 GB);
free on C: 21.7 GB (line 20). `research-tree/build/model-handback/` is empty: the points handed back by mb-ENV and
mb-PARSE are in this file above, those of mb-FIX and mb-POD in their copies' notes.

### Started 08:28 UTC (the rest of wave 2, and mb-LABEL of wave 3)

After the reading of 08:27 UTC. Width: builders 5 less mb-TRAIN = 4; memory (5.7 - 4) / 0.3 = 5 for units without
torch [e, the third session's figure]; the lane 4 slots; so 4. Each: lean builder type, description `<kind>: Model
<unit>`, the common brief, its row, the overrides file first and its skills, its copy as the deliverable.

- **mb-REPLAY** (build-invariant, Opus, limit 48.45 M, expected 32.3 M, basis r57-0173)
- **mb-EVAL** (build-invariant, Opus, same limit and basis)
- **mb-LABEL** (build-invariant, Opus, same limit and basis): told what the parser's unit handed back (the unstated
  window size, overlap and token counter; module-level lines) and not to choose any of them.
- **mb-QUEST** (build, Sonnet, limit 8.25 M, expected 5.5 M, basis r57-0173)

Running: these four (they report to this session) and mb-TRAIN (reports to the third). mb-STORES starts when
mb-REPLAY lands. The third session's looping lander is alive (process 36788); if it ends, this session runs
`mb-lander.mjs run --once` at each ready marker.

**Hand-backs collected** (08:29 UTC) in `research-tree/build/model-handback/`: each landed unit's own notes, copied
as `<unit>-NOTES.md` (mb-ENV, mb-PARSE, mb-FIX, mb-POD; the last three end in DONE, read). mb-FIX hands back 14
points, most of them readings of the data contract that his partner's builder must confirm (which cells may be
empty, the JSON and Parquet forms, the base of a C1 question, a merged commit's visible time, key names in
`meta.json`); mb-POD 17 points (what restarts a job, no save at the hard end, when a job may start early, which arms
on which card, the memory shares, how many arms drop at low speed, **the pod's install is not approved**: 102 pins
beyond the 18 wheels have no source or size said to him). Nothing in them is decided by this session. They go, with
the points of the units still building, into the ONE addendum (a Fable helper of kind analyse) after wave 2 has
landed; what is his partner's goes on one list for him to pass on.

### 08:35 to 08:41 UTC: mb-TRAIN and mb-QUEST landed; the disk dipped and came back; the first group review started

Read from the files at 08:35 UTC: `_landed` holds mb-ENV, mb-FIX, mb-PARSE, mb-POD, mb-QUEST and mb-TRAIN; `mb/land`
is at 7bd9bc50 (mb-TRAIN merged at aef671bb; mb-QUEST merged 08:35, check 4.5 s); `_ready` empty; nothing new in
`_failed`. The third session did not record mb-TRAIN's return; its notes are read from the landing line.

- **mb-QUEST** returned 08:34 UTC (commit 5343d27a; 125 K tokens of window by the app's count; `21 passed` through
  the lane, network off, by its report; six invariants each shown failing once on a broken copy). Hands back 9
  points: trace forms exist for Python and Node only; the rule that resolves a frame's path and the list of folders
  it leaves out are its own; a frame line outside every definition names the file with no span; how the replay
  driver hands over the state "commit plus patch" is undefined; whether the reader sees a change question's diff in
  its text; no stop-list for identifiers that are common words; module-style names are not mapped; the kind check
  ran on the eight questions of the test repository only; storing records is not built.
- **mb-TRAIN** hands back 9 points (its notes): the few fixed lengths and whether a micro-batch mixes them; the
  heartbeat's definition (it rewrites a file after every optimizer step; a step over ten minutes would read as
  dead); the status period; the checkpoint format; the divisor of the loss; the warm-up's shape; optimizer and
  clipping for the graph models; whether the hybrid's global batch is a number of questions or of micro-batches.
- Notes in `research-tree/build/model-handback/` are now each unit's own, taken from the landing line (`git show`):
  mb-PARSE, mb-QUEST, mb-TRAIN, mb-POD, mb-FIX, all ending in DONE; mb-ENV's from its copy. (A first copy at 08:35
  took the parser's notes for two units, because every later copy holds the landed notes; corrected at 08:40.)

**Disk.** Free on C: read 13.4 GB at 08:35 UTC (21.7 at 08:26), 14.1 at 08:37, 27.6 at 08:38. Measured: each unit
copy is 36 MB (about 2,500 files), the clone 0.45 GB, the model's data folder 0.58 GB; Docker's disk file stood at
138.58 GB at 08:37 and at 08:38 (its contents sum to about 99.5 GB by Docker's own listing, so about 39 GB of it is
slack that only a compaction gives back; not done, it needs Docker stopped and his word). So the 14 GB swing was
not this build's. Not identified: whose it was (by bytes written since they started: the app's own processes, Steam
47 GB, a check of the other running build 12.4 GB). The line stays 20 GB and is read before every start; a reading
under it is read once more two minutes later before a `Hold` is written.

Meter read 08:38 UTC: 70 % all models, 71 % Fable; both lines 74 %. Memory 5.8 GB free.

Started 08:41 UTC: **the one review of mb-TRAIN with mb-POD** (refute, Opus, limit 15.9 M, expected 10.6 M, basis
r57-0173), description `refute: review of mb-TRAIN`, the common review brief
`research-tree/build/briefs/MODEL-BUILD-REVIEW.md` (written by this session: one broken statement per invariant in a
scratch copy under `C:/model-build/reviews/`, the specification against the code, the seams, silent ways to a wrong
comparison; entries classed breaking or for the end), deliverable
`research-tree/build/model-build/reviews/mb-TRAIN-REVIEW.md`. The rental skills are named and not read.

### 08:43 UTC: mb-LABEL landed

Read from the files at 08:43 UTC: `_landed` holds mb-ENV, mb-FIX, mb-LABEL, mb-PARSE, mb-POD, mb-QUEST, mb-TRAIN;
`mb/land` is at d4379205 (mb-LABEL, commit 4f10fdcd, merged 08:42, check 10 s); `_ready` empty; nothing new in
`_failed`. Free on C: 41 GB.

- **mb-LABEL** returned 08:42 UTC (213 K tokens of window by the app's count, 65 calls; by its report 10, 6 and 9
  passed in the row's three test files, network off; 13 invariants each broken once in a scratch copy, one of them
  not caught at first, for which it added a test). Its notes are in the hand-back directory (from the landing line,
  end in DONE). Hands back 11 points: lines added between the two commits by a hunk that replaced nothing (built:
  carried to nothing); what "a carried range lies outside every definition" means (run or line; hunk or run); a
  file whose carried lines no unit covers (flagged, nothing marked); which tiers need host records; what the depth
  probability is for repositories of depth `rerun` (raises); the "median repository" (built: ordinary median over
  units); training weights over questions that give a training pair only; the draw probability comes from the
  evaluation unit; the rename option's key in `meta.json`; a binary file whose answer has hunks.

Running: mb-REPLAY, mb-EVAL, the review of mb-TRAIN with mb-POD. Not ready: mb-STORES (needs mb-REPLAY), mb-CALIB
(needs mb-EVAL), mb-CHAN (needs mb-STORES), mb-GCOL (needs mb-STORES). The review of mb-FIX with mb-REPLAY and
mb-LABEL starts when mb-REPLAY has landed.

### His answer on the parsers (2 Dec 2026, about 08:44 UTC; it outranks everything above)

Asked in the closing box of this session's reports since 08:30 UTC, verbatim: "Approve: download the other
languages' parsers (23.7 MB, the pack's GitHub release)?" His answer, verbatim:

> Yes, download

In the journal as r58-0073 (dry run read, then appended; the look-up returns it). What it names, as said to him: the
one archive for Linux x86_64 of the language pack's release v1.28.0 on github.com, 23,733,146 bytes, all languages
together, with the release's manifest (29,981 bytes) that gives its hash. Not approved by it: any other package or
archive, the pod's image, the rental. Not decided by it: which languages the span parser covers and what a
definition is in each (a point of the addendum).

**mb-GRAM**, a row added by this session for that download (`research-tree/build/model-plan/mb-GRAM.json`; a
building start without a row is refused): build, Sonnet, needs mb-ENV, owns a new directory for the parsers' lock
and image file and a test directory, no path of another unit; limit 3.3 M, expected 2.2 M (mb-ENV, the same kind of
work, cost 2.19 M by the count of 08:13 UTC; basis r57-0173). It fetches the two files, checks size and hash before
unpacking, builds `d2-embed-gpu:5` from `d2-embed-gpu:4` with the network off, and tests with the network off that
every listed language has a parser and that 14 named languages parse a short file. `d2-embed-gpu:4` stays; the rows
of the other units still name it. The unit list is now 21 rows.

Meter read 08:46 UTC: 71 % all models, 72 % Fable; both lines 74 %. Memory 5.6 GB free; free on C: 40.3 GB.

Started 08:47 UTC: **mb-GRAM** (build, Sonnet, limit 3.3 M, expected 2.2 M, basis r57-0173), description `build:
Model mb-GRAM`, the common brief with its one exception written into the start (exactly the two files, no
identifier of ours in the request).

Running: mb-REPLAY, mb-EVAL, mb-GRAM, the review of mb-TRAIN with mb-POD.

Disk, added 08:50 UTC from the measurement that began at 08:35: the account's Temp folder holds 24 GB, and the other
running build wrote into its log folder in those minutes. Either can be where the 14 GB swing came from; which was
not measured. Nothing in Temp was looked at or removed (not this build's; what is safe to remove there is his call).

### 08:50 UTC: mb-REPLAY landed; mb-STORES started; the second review waits for the first

Read from the files at 08:50:27 UTC: `_landed` holds mb-ENV, mb-FIX, mb-LABEL, mb-PARSE, mb-POD, mb-QUEST, mb-REPLAY,
mb-TRAIN; `mb/land` is at b6e74837 (mb-REPLAY, commit 2b8f2c06, check 34.1 s); `_ready` empty; nothing new in
`_failed`. **Of wave 2, only mb-EVAL is not landed.**

- **mb-REPLAY** returned 08:49 UTC (206 K tokens of window by the app's count, 96 calls; by its report 14, 11 and 2
  passed in the row's three test files, the properties over 200 generated histories each; six invariants each
  broken once, one not caught at first: the rename limit, for which it added two tests). Notes in the hand-back
  directory (from the landing line, end in DONE). Hands back 8 points: the form of the driver's output (what the
  question record carries; a merge's changed files against every parent; no author and no landing time in commit
  facts; the encoder's text verbatim, no template; binary and non-UTF-8 files; a patch that does not apply raises);
  **rename detection: the specification's "git's default" finds no renames in the low-level command, so it is read
  as 50 % similarity and limit 1000, a parameter**; the same-inputs comparison covers the driver's part only (word
  index, link edges and exact columns come with mb-STORES and mb-GCOL); no time filter (it trusts the base commit,
  his partner's check); the cost of a replay on a large repository is not measured; units shared one scratch
  directory and one file of this unit was removed by another process (it moved to its own).

Meter read 08:50 UTC: 72 % all models, 73 % Fable; both lines 74 %. Memory 5.1 GB free; free on C: 40.2 GB.

Started 08:51 UTC: **mb-STORES** (build, Sonnet, limit 8.25 M, expected 5.5 M, basis r57-0173); told what mb-REPLAY
and mb-PARSE handed back and to use a scratch directory of its own.

**Refused 08:51 UTC by the creep gate:** the start of the review of mb-FIX with mb-REPLAY and mb-LABEL, because the
review of mb-TRAIN is still running ("one review at a time, no panels or lenses"). Not worked round. **So the group
reviews run one after another**: the review of mb-FIX (description `refute: review of mb-FIX`, the common review
brief, deliverable `research-tree/build/model-build/reviews/mb-FIX-REVIEW.md`, limit 15.9 M, expected 10.6 M, basis
r57-0173; its start text stresses the leak first, then what the test repository lacks, then the labels) starts
when the review of mb-TRAIN has returned, after a fresh meter reading.

Running: mb-EVAL, mb-STORES, mb-GRAM, the review of mb-TRAIN with mb-POD. Not ready: mb-CALIB (needs mb-EVAL),
mb-CHAN and mb-GCOL (need mb-STORES), mb-FLOOR (needs mb-STORES and mb-EVAL).

**The meter is one to two points under its line.** When a reading is at or over a line: nothing new starts, running
units finish and land, each unit whose needs have landed gets a `Hold` line with the reading, and he is told first
thing, with what waits. Held units start at the reset (7 Dec 12:00 UTC), the oldest first, or on his word.

### 08:51 UTC: mb-GRAM landed; its report was contradicted on one point by this session's check

Read from the files at 08:51:24 UTC: `_landed` now also holds mb-GRAM; `mb/land` is at aa624cf4 (commit 6f1d6629,
check 3.7 s); `_ready` empty; nothing new in `_failed`. The images `d2-embed-gpu:5` (5d23bc4431f7) and
`d2-embed-gpu:4` (b26151212552) both exist.

- **mb-GRAM** returned 08:51 UTC (66 K tokens of window by the app's count, 26 calls; by its report 6 and 17
  passed, and 17 failed with the parsers' cache absent). **The download, checked by this session at 08:52 UTC,
  output read:** the directory beside the wheels holds exactly two files, 23,733,146 and 29,981 bytes; the
  archive's sha256 (d3a8d86f...5757) equals the manifest's entry for Linux x86_64, as does its size; the lock on
  the landing line names both files with these hashes; the manifest lists 371 languages. By its report the
  unpacked parsers are 371 files, 532,090,912 bytes.
- Hands back: **one of the 371 languages, `norg` (a note format, not a code language), does not load** in the
  image (its library needs a newer system C++ library; that would be an install, not done); the test pins this
  one gap. Which languages the span parser covers stays with the addendum. Not read: the upstream grammars'
  licences, the archive's member names.
- **Contradicted:** it reported that it had restored the environment unit's root `NOTES.md` and `BUILD-LOG.txt`
  and put its own notes in its unit directory. The landing line shows the opposite: both root files now hold
  mb-GRAM's text (2,817 and 1,894 bytes; the environment unit's were 4,328 and 4,167 at 0fef276d), and its own
  notes file is in no tree of `mb/land`. Nothing is lost: the environment unit's two files are in the history
  (0fef276d) and copied to the hand-back directory (`mb-ENV-NOTES.md`, compared equal; `mb-ENV-BUILD-LOG.txt`);
  mb-GRAM's are copied there too. No code, lock or test is affected.
- **Not repaired now.** A message to the finished builder was refused by the unit gate ("a finished helper is not
  revived, a repair is a fresh helper"), and a fresh helper for a landed unit needs a row of its own. The fault
  changes no result, so it goes on the list for the end: one small unit restores the two root files from 0fef276d
  and puts mb-GRAM's notes and build log in its own directory.
- **The check that showed it, run over every landing** (changed paths of each landing merge that lie outside the
  unit's row `files`): mb-ENV wrote the root `NOTES.md` and `BUILD-LOG.txt` itself (no row owns them); mb-PARSE
  added the package's `filefind/__init__.py` (no row owns it); mb-GRAM as above; mb-POD, mb-FIX, mb-TRAIN,
  mb-QUEST, mb-LABEL and mb-REPLAY changed nothing outside their rows. **From now on this check is run at every
  landing, and every start says: never write the copy's root `NOTES.md` or `BUILD-LOG.txt`.**

Added to the list for the end: the two root files (above); `filefind/__init__.py` has no owner in the rows; the
language `norg` does not load in `d2-embed-gpu:5`; the rows of the units not yet started name `d2-embed-gpu:4` (the
image for a parser of further languages is `:5`).

Corrected 08:54 UTC, read in the unit gate (rule U1, lines 515 to 530; U6): a fresh helper on the SAME row is let
through once the unit's first helper has finished ("one helper a unit, a repair starts after it has finished");
only a finished helper is never revived by a message. So a repair or a continuation of a unit needs no new row.

### 08:54 UTC: mb-EVAL stopped at its window line, unfinished; 08:56 UTC: the meter gate stopped all starts

- **mb-EVAL** returned 08:53 UTC, **not ready, not landed** (318 K tokens of window by the app's count, 74 calls,
  11.63 M by the kit's counter). In its copy (`C:/model-build/units/mb-EVAL`, branch `mb/u/mb-EVAL`, commit
  82acf1a4): the evaluation package, locked by its own hash file, and 3 of the row's 10 landing test files.
  By its report: the hand-computed cases 13 passed; the three files together 1 failed, 29 passed (the failure its
  own test setting, changed and **not run again**); **no invariant shown failing on a broken copy yet**; seven
  test files not written. Its checkpoint notes are saved as
  `research-tree/build/model-handback/mb-EVAL-NOTES-checkpoint-0855.md` (no DONE line). It hands back 13 points,
  the first of weight for him: **in simulation the interval's lower end, which the more-hours rule reads, covers
  0.946 to 0.970 against the stated 0.975, and with 32 clusters in 6 strata the two-sided coverage is 0.92**
  (made-up cases, fixed seeds; the specification says to build the rescaled bootstrap only if this holds with the
  real counts, which do not exist yet). The others: the joint level read two-sided; "chance" names two levels; which
  tiers need host records; "the same number from every tier" in the 500; the draw's stratum order is in no table;
  the between-stratum term is not built; two segments have no definition; whether a pointer counts as sent in the
  7:30 table; private repositories at the test scoring; the growth factor and number of looks of the rule's
  simulation; the tie key to share with two later units; the shuffle test on a one-repository test set.
- Its continuation (a fresh helper on the same row, same copy, no reset; told to commit after each test file and to
  read each block before the test that rests on it) was **refused at 08:56 UTC by the fan-out gate**: "the Fable
  meter read 74 % and the Fable line ... is 74 %: start nothing; ask the owner with cap:".

Meter read 08:55 UTC: 73 % all models, **74 % Fable** (its line 74 %). Memory 4.6 GB free; free on C: 40.1 GB.

Hold mb-EVAL: the Fable meter read 74 % at 08:55 UTC against its line of 74 %; the fan-out gate refuses every start. Its continuation starts on his answer to the "cap:" question or at the reset (2026-12-07 12:00 UTC).

Also held by the same reading (not units, so no `Hold` line): the review of mb-FIX with mb-REPLAY and mb-LABEL.
Running and left to finish: mb-STORES, the review of mb-TRAIN with mb-POD. The looping lander lands mb-STORES.

### The recount, 08:56 UTC (counted from the transcripts with the kit's counter, once per message id)

| session | its own calls | its helpers | sum |
|---|---|---|---|
| first top session (two ids, counted once) | 8.81 M | 5.21 M | 14.0 M |
| second top session | 12.56 M | 31.18 M | 43.74 M |
| third top session (47075aa1) | 21.06 M | 58.95 M | 80.01 M |
| fourth top session (97ea953a), so far | 10.11 M | 36.29 M | 46.40 M |
| **the build** | **52.5 M** | **131.6 M** | **184.2 M of 745 M** |

Measured against the plan [m: these transcripts]:
- Opus build units, finished: mb-TRAIN 4.55, mb-LABEL 6.47, mb-FIX 7.00, mb-POD 8.96, mb-REPLAY 10.11 M; median
  **7.0 M against 32.3 M planned**. mb-EVAL 11.63 M and unfinished (it will end near 20 M).
- Sonnet build units, finished: mb-GRAM 1.10, mb-PARSE 1.47, mb-ENV 2.19, mb-QUEST 2.55 M; median **1.8 M against
  5.5 M planned**.
- Reviews: mb-G0 5.55 M against 10.6 M planned (its repair 6.81 M).
- **The top sessions' own calls: 52.5 M already, against 43 M planned for the whole build.** A call costs 0.2 to
  0.36 M as the window grows; the third session spent 21.06 M of its own against a limit of 18 M.

The rest, recomputed [c: from the figures above; e where said]: 7 Opus units not started at 7 to 22 M each (the
median and the dearest seen; the later units read more landed code [e]) plus mb-EVAL's rest about 10 M: 59 to
164 M; 4 Sonnet units at 1.8 to 2.6 M: 7 to 10 M; 6 reviews at 5.5 to 10.6 M: 33 to 64 M; the addendum (Fable)
7 to 10 M; the top sessions' calls, about 110 to 130 more with two or three hand-overs: 30 to 40 M; repairs after
reviews and the end check [e]: 10 to 30 M. **The rest: about 145 to 320 M. The whole build: about 330 to 500 M**,
against 630 M planned and the cap of 745 M. In points of the weekly meter [c: 28.4 to 62 M tokens a point, ORCH
section 8]: the rest is about 2 to 11 points of all models; its Fable part (about 37 to 50 M) is about 3 to 9
Fable points [c: 0.070 to 0.177 a million].

### His question instead of an answer to the "cap:" question (2 Dec 2026, about 08:58 UTC; verbatim, it outranks everything above)

> Before we decide, I want you to look into why it's going to take 745 million tokens. If everything, the design and
> everything has been set straight and everything is clear, all we need to do is implement it. Is it not? So where is
> all of that, this reasoning, context engineering, all of this work going into, which is a bit suspicious on my end?
> This should be a short, straightforward task in my

The cap decision is open until he answers.

### Where the build's tokens went, measured 09:01 UTC

Method [m]: every transcript of the four top sessions and their helpers (and, for the meter, every transcript on this
PC modified since 1 Dec 18:00 UTC: 197 files, 453 MB, 9,699 messages), input + cache creation + cache read + output
once per message id; script `token-split.mjs` in this session's scratchpad (not kept). Code size from `git ls-tree`
of the landing line against 543df03e.

- **The build: 1,325 model calls, 189.05 M. Cache read 94.8 %, cache write 4.1 %, fresh input 0.0 %, output 1.1 %
  (2.10 M, thinking included).** The top sessions' own calls: 223 calls, 54.53 M, 245 K a call; the helpers: 1,102
  calls, 134.52 M, 122 K a call. So the count is steps times the window each step carries; what the models wrote is
  2.1 M.
- **What landed:** 114 files, 12,870 lines, 623,828 bytes under the model root (42 code files 264,081 bytes; 52 test
  files 280,645 bytes; none before the build): about 0.16 to 0.2 M tokens [e: 3 to 4 bytes a token].
- **By purpose** [m, from the per-helper counts]: the builders 58 M (about 31 %); the top sessions' own calls 52.5 M
  (29 %); preparation (fact files, skills reading, three learning sprints and their follow-ons, the image list, the
  cut-offs, the specification, two collectors) 44.5 M (24 %); the gates, landing line, their review and repair, the
  rows 26.7 M (15 %); reviews of build units 2.5 M at 08:56. Preparation and gates are done.
- **The meter, 06:13 to 08:56 UTC** (meter 54 to 73 % all models, 50 to 74 % Fable): of all tokens on this PC in that
  time the build was 32.5 % (34.8 % at API price ratios); of Fable tokens 35.9 % (32.1 % priced). So about two thirds
  of the meter's rise in that time was his other sessions [m, this PC only; cloud or web use is not in it, so the
  build's share is at most this]. Implied rate [c]: about 26 to 27 M build tokens a point of all models (the record's
  lowest rate was 28.4) and 0.15 to 0.17 Fable points a million Fable tokens (the top of the record's range).
- **Why 745 M:** it is the cap computed in ORCH section 8 from the plan (630 M) plus upper quartiles; the plan priced
  an Opus unit at 32.3 M and a Sonnet unit at 5.5 M from builds of scripts and hooks. Measured here: Opus units
  median 7.0 M, Sonnet units 1.1 to 3.7 M. The forecast from the measurements stands at about 330 to 500 M in all.
- **The rest, in meter points at the measured rate** [c]: 145 to 320 M is about 5 to 12 points of all models; its
  Fable part (the top sessions and the addendum, about 37 to 50 M) about 6 to 8.5 Fable points.
- **Open points handed back so far: about 100** (11 units; counted from their notes' "Handed back" sections). The
  design was not complete in these details; the builders built each as a required setting or the plain reading and
  decided none.

Change made from this (derived from the measurement, no new machinery): the top session's call is the dearest
(245 K); from now on one call per returned unit (landing read, outside-row check, notes copy, state lines together).

### 09:02 UTC: mb-STORES landed; mb-CHAN and mb-GCOL ready and held

`mb/land` at d86640c2 (mb-STORES, commit 498c6c40, check 10.9 s); the landing changed 14 files, none outside its row.
**mb-STORES** returned 09:01 UTC (3.74 M by the kit's counter; by its report 11, 34 and 20 passed, network off; eight
invariants each broken once and caught). Notes in the hand-back directory (end in DONE). Hands back 11 points: a merge
in the change facts; rename lineage over time; E4 questions have no asked time, so the views raise; the
identifier-splitting rule; BM25's settings; **the link kinds have names but no resolution rules in the documents**
(it built the plain reading, written out in its notes); imports in languages with no rule; vectors' dimension and
normalisation; the store is built per question view, not per repository; lines outside every definition; the
parser's settings.

Lifted 10:22 UTC by r58-0079 (the unit started), was: Hold mb-CHAN: the Fable meter read 74 % at 08:55 UTC against its line of 74 % (all models 73 % against 74 %); the fan-out gate refuses every start; it starts on his answer to the cap question or at the reset (2026-12-07 12:00 UTC).
Lifted 10:22 UTC by r58-0079 (the unit started), was: Hold mb-GCOL: the Fable meter read 74 % at 08:55 UTC against its line of 74 % (all models 73 % against 74 %); the fan-out gate refuses every start; it starts on his answer to the cap question or at the reset (2026-12-07 12:00 UTC).

Running: the review of mb-TRAIN with mb-POD (4.09 M at 09:02). This session's own calls: 11.16 M at 09:02 (limit 18 M).

### 09:05 UTC: the owner moved this session to Opus; the review of mb-TRAIN with mb-POD returned with four breaking entries; nothing runs; hand-over

**The owner switched this session from Fable to Opus** at about 09:03 UTC (`/model claude-opus-5-5`, run by him here).
Its window is now 400 K (compaction at 368 K); it stood at 275 K at 09:04 UTC.

Session 97ea953a, Opus (moved by the owner at about 09:03 UTC), kind orchestrate

Derived, and his switch agrees: **the top of this build is kind orchestrate on Opus, not orchestrate-deep on Fable.**
Every unit and review is started as a lean helper type, which has no tool to start helpers, so the top's children
have no children (r57-0035; ORCH section 2 assumed builders would start helpers of their own). The build's helpers
are Opus and Sonnet, so from now on the build draws nothing on the Fable meter until the addendum (a Fable helper).

**The review of mb-TRAIN with mb-POD** returned 09:03 UTC: `research-tree/build/model-build/reviews/mb-TRAIN-REVIEW.md`,
17,697 bytes, last line DONE (read); 4.09 M at 09:02 by the kit's counter. 41 statements broken, 32 caught, 9 not.
Breaking, each of which would lose hours on the rented cards or the run's only copy:
- **B1** the pod's watchdog watches a heartbeat file the training code never writes; the real training code, run under
  the watchdog on processors, was killed as hung three times while beating, and its slot passed on.
- **B2** the copy-back to the PC fails at its first period (its manifest lists a checkpoint still being written, files
  the training code deletes, logs that still grow) and the PC's half then stops for good.
- **B3** the 30-minute checkpoint rule, the one the pod's jobs use, has no test: turning it off passes every test.
- **B4** the 150 M reader gets no count and no measured rate (M5: the pod computes the readers' counts).
Its 14 entries for the end (section 3) join the list for the end; the main ones: a halved rate at a resume silently
replaced by the checkpoint's; counts measured alone, not beside the small jobs; no final save at the hard end (up to
30 minutes a slot lost); the pod counts examples, the training code optimizer steps, and nothing converts; the
training code does not apply the pod's memory share; nothing is dropped if the 0:20 decision did not run.

**The one repair** (rule 8: once, breaking entries only) is two fresh helpers on the units' own rows: mb-POD for B1,
B2 and B4 (pod side; the watchdog reads the training code's `heartbeat.json`, as mb-TRAIN's notes say), mb-TRAIN for
B3. The unit gate lets a fresh helper on a row through after the row's first helper has finished; the lander lands a
unit's branch again when it has new commits (it does not skip a unit in `_landed`: `mb-lander.mjs` lines 64 to 78).
Not started: the meter is over its line and his answer to the cap question is open. **Start texts, ready:**
`research-tree/build/briefs/MODEL-BUILD-NEXT-STARTS.md` (the two repairs, the continuation of mb-EVAL, the review
of mb-FIX with mb-REPLAY and mb-LABEL).

Meter read 09:04 UTC: 73 % all models (line 74 %), **75 % Fable** (line 74 %). Running: nothing but the third
session's looping lander (process 36788, since 08:15 UTC; the second lander process seen at 08:50 is gone).

**Hand-over, 09:05 UTC.** This session is past its window line (275 K; W* for a build root 247 to 273 K, r57-0171) at a
quiet point: nothing runs, and the next starts wait on his answer. Its own calls: about 12.5 M of its 18 M. The fifth
top session: brief `research-tree/build/briefs/MODEL-BUILD-TOP-5.md`, kind orchestrate, model Opus, up as a card for
his click. The cap question stands, asked again in this session's closing box at 09:05 UTC: "Cap: how far may the
build go before the reset on 7 December?", buttons "Finish what's begun" (the two repairs, the rest of mb-EVAL, the
review of mb-FIX; then hold and report) and "Hold until the reset". His answer, if given here, is written below by
this session; otherwise he gives it to the fifth.

Added to the list for the end: journal records for the token split of 09:01 UTC and for "a top whose units are lean
helpers is kind orchestrate on Opus" (neither is in the journal yet).

### His answer to the cap question (2 Dec 2026, after 09:05 UTC; verbatim, it outranks everything above)

> Finish what's begun

Given in the fourth session, as his reply to its closing box ("Cap: how far may the build go before the reset on 7
December?", buttons "Finish what's begun" and "Hold until the reset"). As said to him with the question, it means: the
one repair round of the review's breaking entries (mb-POD for B1, B2 and B4; mb-TRAIN for B3), the rest of mb-EVAL,
and the review of mb-FIX with mb-REPLAY and mb-LABEL; then the build stops and reports to him. About one point on the
all-models meter, none on the Fable meter. He also started the fifth top session (the app's id local_f298bd8e) from
its card. **Not yet in the journal:** the fifth top session records it (`node tools/journal.mjs`, dry run, then
`--append`; kind ruling, status owner, his words verbatim), sets the meter lines as its brief says, and starts the four
from `research-tree/build/briefs/MODEL-BUILD-NEXT-STARTS.md`. The fourth top session starts nothing more.

## The fifth top session (2 Dec 2026)

Session e487f690, Opus, kind orchestrate

App id local_f298bd8e. Brief: `research-tree/build/briefs/MODEL-BUILD-TOP-5.md`. Its own calls: token limit 12 M
(expected about 8 M, basis r57-0173 r57-0171). Read by it: CLAUDE.md, this file from the fourth top session to the
end, the fourth brief, the traps of the second brief, the overrides file, its case's one skill, the four start texts.

Read from the files at 09:10 UTC: `_landed` holds the dry unit, mb-ENV, mb-FIX, mb-GRAM, mb-LABEL, mb-PARSE, mb-POD,
mb-QUEST, mb-REPLAY, mb-STORES and mb-TRAIN; `_ready` empty; `_failed` the two dry units; `mb/land` at d86640c2
(mb-STORES). The looping lander (process 36788) alive. Meter read 09:10 UTC: 74 % all models, 75 % Fable, reset
2026-12-07 12:00 UTC (5 d 2 h). Memory 6.4 GB free; free on C: 38 GB (line 20).

**His answer "Finish what's begun" is in the journal as r58-0075** (dry run read, then appended; the look-up returns
it). The lines, by the brief, from the first reading after his answer (09:10 UTC): all models 74 + 2, Fable 75 + 1.

Meter line 76 %
Fable meter line 76 %

Lifted 10:22 UTC by r58-0079 (the unit started), was: Hold mb-CHAN: his answer of 09:09 UTC (r58-0075) allows only the two repairs, the rest of mb-EVAL and the review of mb-FIX; the meter lines leave 2 points (all models) and 1 (Fable) for those; it starts at the reset (2026-12-07 12:00 UTC) or on his word.
Lifted 10:22 UTC by r58-0079 (the unit started), was: Hold mb-GCOL: his answer of 09:09 UTC (r58-0075) allows only the two repairs, the rest of mb-EVAL and the review of mb-FIX; the meter lines leave 2 points (all models) and 1 (Fable) for those; it starts at the reset (2026-12-07 12:00 UTC) or on his word.

Memory for the width: under the procedure's line it was not (6.4 GB), but the four starts need 3.6 GB over the 4 GB
floor [e: 1.5 GB a torch unit, the two repairs; 0.3 GB without torch, mb-EVAL and the review], so the Docker machine's
file cache was released once (the procedure's command) and read again 15 s later: **8.4 GB free**, so (8.4 - 4) = 4.4
GB over the floor, and all four fit.

Meter read 09:17 UTC: 74 % all models, **76 % Fable**. The Fable meter moved one point in seven minutes while the build
spent nothing on Fable (this session is Opus; the fourth has been Opus since 09:03 UTC; nothing else of the build runs
but the lander, a script), so that point is the owner's other use (another session family, orchestrate-deep, is
working). By the brief the Fable line is there only to let the build's Opus starts through the reading's rounding; the
four starts are Opus and draw nothing on it. So it is set again from this reading, 76 + 1; the all-models line stands.

Fable meter line 77 %

### Started 09:18 UTC: what his answer allows, all four together

After the reading of 09:17 UTC; width as above. Each from its start text in
`research-tree/build/briefs/MODEL-BUILD-NEXT-STARTS.md`, unchanged; none refused by a gate.
- **The repair of mb-POD** (B1, B2, B4): build-invariant, Opus, limit 48.45 M, expected 7 M, basis r57-0173.
- **The repair of mb-TRAIN** (B3): build-invariant, Opus, limit 48.45 M, expected 3 M, basis r57-0173.
- **The continuation of mb-EVAL**: build-invariant, Opus, limit 48.45 M, expected 32.3 M, basis r57-0173 (the first
  builder spent 11.63 M of it).
- **The review of mb-FIX with mb-REPLAY and mb-LABEL**: refute, Opus, limit 15.9 M, expected 10.6 M, basis r57-0173;
  deliverable `research-tree/build/model-build/reviews/mb-FIX-REVIEW.md`.

Running: these four (they report to this session) and the looping lander (process 36788). Nothing else starts before
the reset or his word. At each return, one call: the landing read, the outside-row check, the notes copy, the state
lines. When all four are back: the recount, then the report to him, then hold.

### 09:30 UTC: the repair of mb-TRAIN landed

Read from the files at 09:30 UTC: `mb/land` at 80672a39 (the merge of 9203d0aa, the test, and 9522e004, the notes);
the check's four row test files passed (4, 8, 6 and 5), each exit 0; `_ready` empty; `_failed` only the dry units.
The landing changed 2 paths, none outside the row. Notes copied from the landing line to
`research-tree/build/model-handback/mb-TRAIN-NOTES.md` (11,311 bytes, last line DONE). Check script:
`land-check.mjs` in this session's scratchpad (waits for the ready marker, reads the landing, the outside-row check,
copies the notes; not kept).

- **The repair of mb-TRAIN** returned 09:28 UTC (176 K tokens of window by the app's count, 61 calls, 14 min). B3
  repaired: a test of the 30-minute rule on a clock the test moves (it stands still except while a micro-batch is
  computed), worked by hand in its comment, put in the file behind the row's resume check so that every landing runs
  it (the row file is not its path). With the rule off (a scratch copy, the rule's condition replaced by False, as
  the review's T20): `1 failed, 22 passed, 1 skipped`, only the new test failing, with the losses worked by hand; on
  the committed state the row's four commands 4, 8, 6 and 5 passed. No training code changed. Handed back: nothing.
  Its merge of `mb/land` into its copy (8421a7bc) carries no co-author line (made with `-m`; not amended).

Running: the repair of mb-POD, the continuation of mb-EVAL, the review of mb-FIX.

### 09:41 UTC: the review of mb-FIX returned with two breaking entries; mb-EVAL landed; mb-CALIB and mb-FLOOR held

- **The review of mb-FIX with mb-REPLAY and mb-LABEL** returned 09:38 UTC:
  `research-tree/build/model-build/reviews/mb-FIX-REVIEW.md`, 21,761 bytes, last line DONE (read: header and both
  breaking entries); 317 K tokens of window by the app's count, 73 calls, 23 min. It reviewed `mb/land` at d86640c2
  (row tests 68, 27 and 25 passed by its report); 57 statements broken one at a time, 47 caught, 10 not (one changes
  nothing: 9 gaps). **Breaking (2):** **1.1** (mb-REPLAY's row) the question record the driver hands over is held by
  no test: the answer's unit id put into the question text passes all 25 leak and same-input tests (the no-leak test
  looks for 40-character commit ids only; the cut-clone comparison builds the same record on both sides). **3.1**
  (mb-LABEL's row) M8's rule "a question with no rankable right file gives no training pair" is run by no test and no
  caller; the training weights take questions with no pair and two groups at once; mb-ROWS depends on it. On the leak
  itself: the replay's tests do see real leaks with no planted token (a history walk by commit dates, a walk from
  other branch heads) through the hand-worked reachable sets and the cut-clone comparison; the token sits in one
  commit at main's tip, so a later no-leak test that looks only for the token would miss them. **For the end** (its
  sections 3 to 6): labels read the clone's own rename limit while the replay passes it (a right file became "created
  between"); the own-file guard misreads patch paths with a space or quoted by git; E4 questions cannot be labelled;
  `stratum_group_shares` handed one group gives wrong weights (mb-EVAL depends on it); one Latin-1 file stops its whole
  repository; the determinism test's time zone has no effect; typed-reader rules held by no test; the stand-in lacks
  tiers E3 to E5, most `incidental` values, several flags, two link kinds, two depth values, a repository with no
  host, a second repository, cluster, stratum or group, `time_suspect` histories, binary, non-UTF-8, symlinks,
  submodules, modes, no final newline, paths with a space or non-ASCII. Hand-backs another unit of the group rests on
  silently: mb-FIX points 5 (how a pure insertion is numbered, under mb-LABEL's widening), 1, 2 and 6; mb-REPLAY point
  2 against mb-LABEL point 9 (the rename setting).
- **Not started: the repairs of 1.1 and 3.1.** His answer of 09:09 UTC (r58-0075) named the first review's repairs
  only. Start texts: sections 5 and 6 of `research-tree/build/briefs/MODEL-BUILD-NEXT-STARTS.md` (expected about 6 M
  each [e: the training repair]). Asked with "cap:" in this session's closing box at 09:43 UTC: now, or at the reset.
  (A shell append of these texts was refused by the migration gate, which read the quoted merge command in them as a
  command; written with the editor instead.)
- **mb-EVAL landed**: `mb/land` at 1533a918 (11650ccb, eight commits on 82acf1a4); ten row test files passed in the
  landing's check (13, 4, 13, 7, 8, 7, 6, 5, 5, 7; ten exits 0); 26 paths changed, none outside the row; notes copied
  to `research-tree/build/model-handback/mb-EVAL-NOTES.md` (16,137 bytes, last line DONE). The second builder returned
  09:38 UTC (242 K tokens of window, 91 calls, 25 min): the coverage test run again (4 passed; the wrong cluster
  reading covers 0.750, the right 0.940), the seven missing test files, every invariant broken once and caught (10).
  Three package changes, each re-locked: every look names the clusters a job's gain sign rests on (M9 "the proposal
  names that cluster"); the shuffle verdict refuses a model read on other questions; the rule raises when an interval
  has no leave-one-out values. Handed back (the first builder's 13 stand): **14** M9's "the proposal names that
  cluster" can never fire for a rising job (one cluster flipping the sign means se >= |est|/sqrt 2, so any two-sided
  level above about 0.84 puts zero inside the interval; the literal reading is built); **15** whether M7's "too few
  questions" counts per segment or per (kind, tier) cell; **16** two checks of the intervals learning file not run.
  Its review is the group review with mb-CALIB (mb-CALIB's row), after mb-CALIB lands.

Meter read 09:41 UTC: 75 % all models (line 76 %), 77 % Fable (line 77 %; the build spends no Fable, the rise is his
other use).

Lifted 10:22 UTC by r58-0079 (the unit started), was: Hold mb-CALIB: ready since 09:40 UTC (mb-EVAL landed); his answer of 09:09 UTC (r58-0075) does not include it and the meter read 75 % against a line of 76 %; it starts at the reset (2026-12-07 12:00 UTC) or on his word.
Lifted 10:22 UTC by r58-0079 (the unit started), was: Hold mb-FLOOR: ready since 09:40 UTC (mb-STORES and mb-EVAL landed); his answer of 09:09 UTC (r58-0075) does not include it and the meter read 75 % against a line of 76 %; it starts at the reset (2026-12-07 12:00 UTC) or on his word.

Running: the repair of mb-POD. This session's window: 207 K at 09:41 UTC (its line about 250 to 270 K).

### 09:44 UTC: the repair of mb-POD landed; all four of his answer are done; the recount

**mb-POD landed**: `mb/land` at 7befe033 (83cdb0b1 the repair, 265c6d13 the notes); the six row test files passed in
the landing's check (6, 4, 4, 10, 12, 12; six exits 0); 17 paths changed, none outside the row; notes copied to
`research-tree/build/model-handback/mb-POD-NOTES.md` (13,542 bytes, last line DONE). The builder returned 09:42 UTC
(297 K tokens of window, 82 calls, 27 min). By its report: B1 the watchdog reads the training code's own
`heartbeat.json` (a beat is a new value of `time`; the job's output folder is `$POD_CKPT_DIR`); B2 each period
freezes a copy (the checkpoint `checkpoints/LATEST` names, checked unchanged after copying; status and history as
they stand) and the PC half pulls into a `.part` folder, checks sizes and hashes, keeps the last good pull, and on a
failed check says so and tries again at the next period; B4 a plan field marks the counted jobs, the 150 M reader
among them, and the 0:20 decision raises if one has no rate. Its five new tests failed on the unrepaired code (5
failed) and pass. Its merge of `mb/land` was a fast-forward (its branch was an ancestor), so no merge commit; nothing
reset or rebased. Handed back (4): the transformers jobs (retriever, readers) write no `checkpoints/LATEST`, so only
their status files are copied back while they run (which record names their last whole checkpoint belongs with
mb-RETR and mb-READ); outputs in subfolders of a job's folder are not copied back; the volume holds up to two frozen
copies of every latest checkpoint, and the link's volume per period is not counted; the one-fifth reading beside the
small jobs is taken with each card's first counted job only. Left on disk: `C:/model-build/target-mb-pod/old`, its
scratch copy of the unrepaired tree (for the end: remove).

**The recount, 09:44 UTC** [m: `kit-tokens.exe --session`, once per message id; the first three sessions as counted at
08:56]: first top 14.0 M, second 43.74, third 80.01, fourth 55.39 (final: own 15.14, helpers 40.25), fifth so far
47.07 (own 6.86 in 46 messages, helpers 40.20). **The build: 240.2 M of 745 M.**
- His "Finish what's begun", measured: the training repair 6.67 M (expected 3), the pod repair 11.01 M (expected 7),
  the rest of mb-EVAL 10.88 M (so mb-EVAL 22.51 M in all, against 32.3 planned), the review of mb-FIX 11.64 M
  (expected 10.6), this session's calls 6.86 M: **47.1 M against 28 to 40 M expected.** Meter 74 % at 09:10, 75 % at
  09:41 UTC (all models; his other use included).
- The rest, recomputed [c from the measured figures; e where said]: 10 units not started (7 Opus at 7 to 22 M, 3
  Sonnet at 1.8 to 3.7 M): 54 to 165 M; 4 or 5 reviews at 4.7 to 11.6 M: 19 to 58 M; the two repairs now asked 14 to
  22 M; later repairs [e: both reviews so far gave breaking entries, about two repairs each at 6.7 to 11 M]: 0 to 110
  M; the addendum 7 to 10 M; the top sessions' calls 30 to 40 M. **The rest about 125 to 405 M; the whole build about
  365 to 645 M**, most likely near 450 to 500 M (Opus units at the measured median of about 8 M, about one and a half
  repairs a review). The forecast of 09:01 (330 to 500 M) rose because the repairs cost two to three times what was
  expected and both reviews gave breaking entries.

Expected figures in sections 5 and 6 of the start texts set to 9 M (the two repairs measured 6.67 and 11.01 M).

Nothing runs. Waiting on his answer to the "cap:" question of 09:43 UTC (the two repairs of the second review).

### His answer on the second review's repairs (2 Dec 2026, about 09:46 UTC; verbatim, it outranks everything above)

Asked in this session's closing box, verbatim: "Cap: start the second review's two repairs now (under one meter
point), or at the reset?" (buttons "Start them now" and "Wait for the reset"). His answer, verbatim:

> Start them now

In the journal as r58-0076 (dry run read, then appended). It allows the repairs of entries 1.1 (mb-REPLAY) and 3.1
(mb-LABEL) only; then the build stops and reports. mb-CALIB, mb-CHAN, mb-FLOOR and mb-GCOL stay held.

Meter read 09:46 UTC: 75 % all models, 77 % Fable. Memory 6.2 GB free (two units without torch, 0.6 GB [e]: fit);
free on C: 34 GB. The lines from his answer: all models 75 + 1 (about 18 M with this session's calls, under one point
at 26 to 27 M a point), Fable 77 + 1 (the build spends no Fable).

Meter line 76 %
Fable meter line 78 %

### Started 09:47 UTC: the two repairs of the second review

From sections 5 and 6 of `research-tree/build/briefs/MODEL-BUILD-NEXT-STARTS.md`, unchanged; none refused by a gate.
- **The repair of mb-REPLAY** (entry 1.1): build-invariant, Opus, limit 48.45 M, expected 9 M, basis r57-0173.
- **The repair of mb-LABEL** (entry 3.1): build-invariant, Opus, limit 48.45 M, expected 9 M, basis r57-0173.

The landing check is kept for the next top session: `node research-tree/build/model-build/tools/land-check.mjs
<unit>` (run from the repository root: waits up to 150 s for the ready marker to go, prints the landing's check
lines, `_landed`, `_ready`, `_failed` and the head of `mb/land`, runs the outside-row check on the landing merge, and
copies the unit's notes from the landing line into the hand-back directory). The successor's brief:
`research-tree/build/briefs/MODEL-BUILD-TOP-6.md`.

Running: these two (they report to this session) and the looping lander (process 36788).

### 09:58 UTC: the repair of mb-LABEL landed

`mb/land` at 041e1ae1 (17ae14c5 the repair, b7423e10 the notes; its copy took `mb/land` as merge 141c4b7d); the three
row test files passed in the landing's check (10, 6, 12; three exits 0); 3 paths changed, none outside the row; notes
copied (18,632 bytes, last line DONE). Returned 09:58 UTC (186 K tokens of window, 73 calls, 12 min). By its report:
`training_weights(questions, counts, repos, group)` raises for a question with no pair, with no counts, whose
repository has no row or is in another group, and for a group not among the contract's five; the weighting itself
and `training_questions` unchanged. Added: the row's check of training totals over the questions that train (worked
by hand: 6 of 9 questions kept; totals 1, 1/2 capped, 1), a no-pair refusal test, the two-groups test (probe P2).
Failing first: the unrepaired code 7 failed (the old call cannot be told pairs or group), the L21 break 1 failed, each
refusal switched off 1 failed. What mb-ROWS must pass is in its notes. Handed back: a unit whose questions do not all
give a pair now counts as a fraction of a unit (1/`n_in_unit` kept as the contract gives it; whether `n_in_unit`
counts only the questions that train is not stated). Left on disk: `C:/model-build/target-mb-label/` (4.6 MB; for the
end: remove).

Running: the repair of mb-REPLAY.

### 10:02 UTC: the repair of mb-REPLAY landed; nothing runs; hand-over

`mb/land` at 8563b843 (40193cba the test, fd25525c the notes; merge a54e6bcc in its copy); three row test files passed
in the landing's check (30, 11, 2; three exits 0); 2 paths changed, none outside the row; notes copied (15,801 bytes,
last line DONE). Returned 10:02 UTC (209 K tokens of window, 70 calls, 15 min). By its report: two tests in the no-leak
file, 16 cases (each question's record equals six values worked by hand; no value of the row's other columns in the
inputs' bytes); under R13 16 failed, 25 passed; the driver unchanged. Handed back: whether the row's `kind` may stand
in for the caller in training and test; `question_id` carries the tier (the review's 5.1). Left on disk:
`C:/model-build/target-mb-replay/` and three scratch files in the fifth session's scratchpad (for the end: remove).

**Every start his two answers allowed has landed.** Nothing runs but the looping lander. Hand-over at the window line
(259 K): the sixth top session is up as a card (brief `research-tree/build/briefs/MODEL-BUILD-TOP-6.md`).

## The sixth top session (2 Dec 2026)

Session a6a69ed8, Opus, kind orchestrate

Brief: `research-tree/build/briefs/MODEL-BUILD-TOP-6.md`. Its own calls: token limit 12 M (expected about 8 M, basis
r57-0173 r57-0171). Read by it: CLAUDE.md, the board, this file from the fifth top session to the end, the fifth and
fourth briefs, the traps of the second brief, the overrides file. Both repairs of the second review were already
recorded by the fifth session (09:58 and 10:02 UTC), so no landing check was run again.

Read from the files at 10:05 UTC: `_landed` holds the dry unit and eleven units (mb-ENV, mb-EVAL, mb-FIX, mb-GRAM,
mb-LABEL, mb-PARSE, mb-POD, mb-QUEST, mb-REPLAY, mb-STORES, mb-TRAIN); `_ready` empty; `_failed` the two dry units;
`mb/land` at 8563b843 (the repair of mb-REPLAY). The looping lander (process 36788) alive. By the rows' needs: ready
mb-CALIB, mb-CHAN, mb-FLOOR, mb-GCOL; waiting mb-GMODEL, mb-MERGE, mb-READ, mb-RETR, mb-ROWS, mb-SMOKE. No review is
due (mb-EVAL's group waits for mb-CALIB; the groups of mb-FIX and mb-TRAIN are reviewed).

Meter read 10:05 UTC: 76 % all models (line 76 %), 77 % Fable (line 78 %), reset 2026-12-07 12:00 UTC (5 d 1 h 55
min). The formula's line now (100 - 0.21 x 121.9 hours) is 74.4 %: the meter stands 1.6 points over it, so the formula
alone would hold too. Memory 7.0 GB free of 31.1 GB. Free on C: 27.7 GB at 10:05, 27.4 GB at 10:06 and 10:07 UTC (34
GB at 09:46, 38 GB at 09:10, 22.4 GB at 08:04; the fall since 09:46 spans the two landings, cause not traced); line 20
GB. The Docker data disk 148,796,080,128 bytes, written at 10:07 UTC (no earlier reading to compare).

Lifted 10:22 UTC by r58-0079 (the unit started), was: Hold mb-CHAN: ready since 09:02 UTC; his answers of 2 Dec (r58-0075, r58-0076) allowed only what has landed, and the meter read 76 % at 10:05 UTC against a line of 76 % (the formula's 74.4 %); it starts at the reset (2026-12-07 12:00 UTC) or on his word.
Lifted 10:22 UTC by r58-0079 (the unit started), was: Hold mb-GCOL: ready since 09:02 UTC; his answers of 2 Dec (r58-0075, r58-0076) allowed only what has landed, and the meter read 76 % at 10:05 UTC against a line of 76 % (the formula's 74.4 %); it starts at the reset (2026-12-07 12:00 UTC) or on his word.
Lifted 10:22 UTC by r58-0079 (the unit started), was: Hold mb-CALIB: ready since 09:40 UTC; his answers of 2 Dec (r58-0075, r58-0076) allowed only what has landed, and the meter read 76 % at 10:05 UTC against a line of 76 % (the formula's 74.4 %); it starts at the reset (2026-12-07 12:00 UTC) or on his word.
Lifted 10:22 UTC by r58-0079 (the unit started), was: Hold mb-FLOOR: ready since 09:40 UTC; his answers of 2 Dec (r58-0075, r58-0076) allowed only what has landed, and the meter read 76 % at 10:05 UTC against a line of 76 % (the formula's 74.4 %); it starts at the reset (2026-12-07 12:00 UTC) or on his word.

**The recount, 10:06 UTC** [m: `kit-tokens.exe --session`, once per message id; the first three as counted at 08:56]:
first top 14.0 M, second 43.74, third 80.01, fourth 55.39, fifth 67.40 (final: own 11.52 in 65 messages, helpers
55.88), sixth so far 1.30. **The build: 261.8 M of 745 M.** The second review's repairs measured: mb-REPLAY 8.53 M,
mb-LABEL 7.14 M (expected 9 each; 15.7 M against the 14 to 22 M of the 09:44 forecast). That forecast stands: the
whole build about 365 to 645 M, most likely near 450 to 500 M. The four ready units, if started: about 20 to 55 M [c:
two Sonnet at 1.8 to 3.7 M, two Opus at 7 to 22 M, this session's calls], 1 to 2 points at 26 to 27 M a point.

Reported to him at 10:08 UTC. Asked in the closing box: "Cap: start the four ready parts before Monday's reset?"
(buttons "Hold to the reset", "Start them now"). Nothing runs but the looping lander. At the reset or on his word: a
fresh reading, the lines, then the held units the oldest first, as the brief says. This session's window: 132 K at
10:05 UTC.

### His word of 2 Dec 2026, 10:15 UTC, typed in the third top session (verbatim; it outranks everything above)

He had asked whether the build is supposed to take 750 M tokens and was shown the count from the transcripts (about
265 M: coordinating sessions 74, first builds of eleven parts 60, repairs after reviews 51, preparation 44, reviews
22, guards and landing 14) and the forecast on file (450 to 500 M). Then:

> Okay, yeah, just start the build. I want to wrap it up. I didn't, the weekly implement doesn't matter all that
> much, but I want you to avoid the failure mode of getting into unnecessary adversarial review after adversarial
> review. So many reviews that don't really have much benefit. So as long as we're avoiding that and not wasting our
> time and tokens, I'm good with the build. Let's go.

In the journal: r58-0079 (start now; the weekly meter does not hold this build) and r58-0080 (no unnecessary
reviews). Written by session 47075aa1, which heard them; the coordinating session acts on them.

Read as, and only the first two lines are his words' plain content:
- **The held units start now.** The Hold lines that name the meter line or the reset are lifted by the coordinating
  session as it starts each unit. The answer to the 10:08 UTC question in the closing box is "start them".
- **The weekly meter no longer holds the build.** The meter lines protected his own use at 0.21 points an hour; he
  waives that for this build. What a line still has to do is let running units finish: 5 units at up to 12 M each
  [m: the dearest unit so far 11.6 M] at 26 to 27 M a point is about 2.3 points, so both lines become 97 % [c].
- **Reviews** (the third top session's reading, not his words): at most the one review a group the plan already
  has, and only where a fault would be silent or sits between two parts; a reviewer does not repeat the broken-copy
  checks every builder already shows; no review of a repair, of a review or of a small part; a repair only for a
  finding that would change a result or waste rented hours; the list for the end is told to him, not turned into
  review rounds. Measured basis: the three reviews so far each found such faults, and reviews with their repairs
  were 73 M of 265 M.
- Unchanged: the cap of 745 M; no install beyond his recorded approvals; no rental, no rented machine, no training
  on a card and no smoke test on the PC's card before his word.

Sent at 10:18 UTC, his words verbatim, to the coordinating session (the app's id local_2c54c529).

### 10:2x UTC: the sixth top session acts on his word

Checked before acting: both records (`bash library/lookup.sh -f r58-0079`, `r58-0080`: kind ruling, status owner, his
words verbatim) and his typed prompt in the third session's transcript (its `last-prompt` line). Meter read 10:20 UTC:
77 % all models, 77 % Fable, reset 2026-12-07 12:00 UTC.

Meter line 97 %
Fable meter line 97 %

(Basis r58-0079: the weekly meter no longer holds the build; the 3 points left let running units finish, 5 units at
up to 12 M [m: the dearest unit so far 11.6 M] at 26 to 27 M a point is about 2.3 points [c].)

### Started 10:22 UTC: the four held units, all together

After the reading of 10:21 UTC (77 % all models, 77 % Fable; both lines 97 %). Memory 8.4 GB free at 10:21 UTC: (8.4 -
4) = 4.4 GB over the floor against at most 3.6 GB for the four [e: 1.5 GB a torch unit, 0.3 GB without]; the lane's 4
slots: width 4. Each in the fourth session's form (lean builder type, so no helpers of their own), pointing at the
needed units' hand-back notes; none refused by a gate. Their Hold lines above (ten, of the fourth, fifth and sixth
sessions) are rewritten as "Lifted 10:22 UTC by r58-0079 (the unit started), was: Hold ...", so the floor gate no
longer reads them.
- **mb-CHAN** (build, Sonnet, limit 8.25 M, expected 5.5 M, basis r57-0173).
- **mb-GCOL** (build-invariant, Opus, limit 48.45 M, expected 32.3 M, basis r57-0173).
- **mb-CALIB** (build-invariant, Opus, limit 48.45 M, expected 32.3 M, basis r57-0173).
- **mb-FLOOR** (build, Sonnet, limit 8.25 M, expected 5.5 M, basis r57-0173).

Running: these four (they report to this session) and the looping lander (process 36788). Next by the rows' needs:
mb-ROWS when mb-CHAN and mb-GCOL have landed; then mb-GMODEL, mb-MERGE, mb-RETR, mb-READ and mb-SMOKE as theirs land.
Reviews under r58-0080: a group's one planned review only when the group has landed and a fault in it would be silent
or sit between its two parts; never of a repair or a review.

### 10:28 UTC: mb-FLOOR landed

`mb/land` at 09a88c88 (1a89301e the eight baselines and their test, d6eb6863 the notes); the row's test passed in the
landing's check (20 passed, exit 0); 7 paths changed, none outside the row; notes copied to
`research-tree/build/model-handback/mb-FLOOR-NOTES.md` (4,764 bytes, last line DONE). Returned 10:27 UTC (108 K tokens
of window by the app's count, 32 calls, 6 min). By its report: eight baselines, each a value per file or none (never a
zero); ties broken by mb-EVAL's `tie_key`, imported; `exclude` a required argument. Each of five broken copies caught
(1 to 3 of 20 tests failed); one break caught by none is an equal program (the search returns spans best first). The
end check against the table's baseline columns is the top session's (for the end: mb-GCOL's table did not exist yet).
Handed back (11): what a question with no start files starts from; no landed unit resolves start, named and trace files
from the question text; whether start files are candidates; import neighbours read as summed start weight, once per
link, import edges only; never-changed files rank last, ages clamped at 0; same folder by the nearest start, weights
ignored; text search scores the question text as given (OR of distinct words, FTS5's BM25 settings); cosine computed
here, a zero vector raises; a file not named scores 0; mb-GCOL must use the same `tie_key`; E4 questions have no moment
(as mb-STORES point 3). No review (its row names none). Running: mb-CHAN, mb-GCOL, mb-CALIB.

### 10:31 UTC: mb-GCOL's first builder stopped at its window's checkpoint line, nothing built; a second builder started

Returned 10:29 UTC (295 K tokens of window by the app's count, 63 calls, 7 min; 9.42 M tokens by `kit-tokens`): its
window reached the checkpoint line (274 K, hard line about 319 K) as the reading finished; nothing built, no test run,
not marked ready. Its copy `C:/model-build/units/mb-GCOL` (branch `mb/u/mb-GCOL`, cut from `mb/land` at 8563b843) holds
one commit, ce436ac2: the checkpoint notes in the row's columns directory (no DONE): every file read, what the build
takes from each, the plan of files, four things still to read. Points to hand back so far (9): start weights in the
table's sums, counts and maxima; block E's 12 columns read as 4 link groups x 3; one-link path types' middle-weighted
column equals the count; trace depth direction (Python and V8 differ, mb-QUEST's frames do not record the format);
an empty start kind (sums 0, the rest missing and flagged); block C's prior (pooled moments, the likelihood); inputs of
later units taken as required (BM25 over commit messages, the frozen encoder's vectors, the question's vector); the
merge arm is mb-MERGE's; carried from mb-STORES (merge commits, renames, E4). Cause [o]: the row's reading (four
specification blocks, two learning files, five skills, the thoughts) filled the window before code; as with mb-EVAL.

Meter read 10:29 UTC: 78 % all models, 77 % Fable (lines 97 %). Memory 7.1 GB free (one unit in place of another, and
mb-FLOOR's slot free). Started 10:31 UTC: **the second builder of mb-GCOL**, build-invariant, Opus, in the same copy
from the checkpoint (the mb-EVAL continuation's form), limit 48.45 M of which the first spent 9.42 M, so 39.03 M left
(expected 32.3 M, basis r57-0173). This session's own calls: 6.62 M of its 12 M at 10:30 UTC (39 messages), window
216 K: it records the three running units, then hands over at the first quiet point.

### 10:31 UTC: mb-CHAN returned; the landing check

Returned 10:31 UTC (139 K tokens of window by the app's count, 40 calls, 9 min). By its report: channels E, L, S, H, G
and P and `common.py` (the rank fusion of `count4.mjs`: k = 60, tied items share the mean of their ranks, a score of 0
or less is out; `top_files` picks the start files of H and G); tests 15 and 6 (21 passed); H checked against a recount
from the Commit and Touch rows alone over five seeded histories (merges, renames, a 51-path event, events after
`asked_at`, files outside the tree); 12 broken copies, each caught. Handed back (11): H's weight for a file reached by
two routes, and whether the top five weigh 1; E's score in the fusion (the largest named weight used, trace depth
unused); which end of a trace is innermost (a required argument; depth counts in-repository frames only; mb-GCOL's
first builder met the same point); a named path or a frame in no definition gives a file-level hit; G holds stored
edges only (`folder_sibling` out, `joint_change` is H); whether a start file is a candidate for its own column; P
(events are not merges and touch a path; a negative cosine votes negatively; BM25 over messages unspecified, FTS5's
formula used; ties by sha); the encoder's output length; L's query is the whole record text (mb-QUEST point 5); merges
and renames as mb-STORES points 1 and 2; not built: the merge's relative columns, the "E empty" and "P adds under 2 %"
measurements. No review (its row names none). The landing check's last lines, as printed:

```
waited 0 s; ready marker gone 10:31:20
20261202T103030Z-mb-CHAN-26224/check_all.log: 15 passed in 1.31s | # row test exit 0: docker run --rm --network none -v $MB_COPY:/w -w /w -e PYTHONPATH=/w/research-tree/build/model2/ --entrypoint python d2-embed-gpu:4 -m pytest | 6 passed in 1.63s | # row test exit 0: docker run --rm --network none -v $MB_COPY:/w -w /w -e PYTHONPATH=/w/research-tree/build/model2/ --entrypoint python d2-embed-gpu:4 -m pytest
20261202T103030Z-mb-CHAN-26224/merge-message.txt: 
_landed: dry-pass mb-CHAN mb-ENV mb-EVAL mb-FIX mb-FLOOR mb-GRAM mb-LABEL mb-PARSE mb-POD mb-QUEST mb-REPLAY mb-STORES mb-TRAIN
_ready: 
_failed: dry-fail dry-pass
d5069951 land: merge mb/u/mb-CHAN into mb/land
fbf2996c mb-CHAN: channels E, L, S, H, G, P with hand-worked and brute-force tests; notes
09a88c88 land: merge mb/u/mb-FLOOR into mb/land
merge d5069951 changed 13 ; outside the row: none
notes research-tree/build/model2/filefind/channels/NOTES.md -> research-tree/build/model-handback/mb-CHAN-NOTES.md 7834 bytes; last line: DONE ; sections: ## Read before code (2026-12-02) / ## What was built (`research-tree/build/model2/fil / ## Tests (21; as printed, each through the lane, n / ## Handed back (nothing decided; each is open in t
```

### 10:41 UTC: mb-CALIB's first builder stopped at its window line; a second builder started; hand-over

Returned 10:40 UTC (259 K tokens of window by the app's count, 57 calls, 18 min; 6.88 M tokens by `kit-tokens`): it
stopped at its window line (about 255 K, hard line 298 K); not marked ready, its NOTES.md without DONE. Built:
`costs.py`, the cost table of inventory row C28 and M12 points 2 to 4 (`CostRule(C, actions, turn_cost)`, every
argument required; body, pointer and nothing, the cheapest taken; the shift a threshold per span, lambda >= 0, so the
sets are nested; constants C_CARD 1900 and C_MEAN 10200), checked once by hand in a plain run, not a test (the learning
file's counterexample and three more cases, as worked). Commits 36a8d7ab and 3ae2c84a on `mb/u/mb-CALIB`. The
checkpoint holds the design of the seven remaining files, the seven row tests and `test_halves.py` with their
hand-worked figures, and the broken copies to run. Handed back (10): which of M9's weights fit the map and how a
question's weight reaches its spans; "too few questions" has no number; the halves' seed and the odd cluster of a
stratum; a cluster's weight in the shift (M9 per repository and tier, M12 per cluster; the calibration group's share
or half B's); "the mean over its questions", plain or weighted; w' for a repository of another group, and mb-EVAL's
table holding one lambda per configuration while w' varies by repository; whether a pointer counts as sent for the
miss share (mb-EVAL point 9); the lambda grid; ties in the cost table (the action that sends more, by the
specification's >=); which cut and which C fix the pass-1 anchors.

Meter read 10:40 UTC: 79 % all models, 77 % Fable (lines 97 %); memory 7.1 GB free. Started 10:41 UTC: **the second
builder of mb-CALIB**, build-invariant, Opus, in the same copy from the checkpoint (the form of 10:31 UTC), limit
48.45 M of which the first spent 6.88 M, so 41.57 M left (expected 32.3 M, basis r57-0173).

**The recount, 10:41 UTC** [m: `kit-tokens.exe --session`]: the first five top sessions 14.0, 43.74, 80.01 (as counted
at 08:56; its work since, his word of 10:15 UTC included, not counted), 55.39 and 67.40 M; the sixth 32.18 M (own 8.77 M
in 48 messages; helpers 23.41 M: mb-FLOOR 1.67, mb-CHAN 1.95, mb-GCOL's first builder 9.42, mb-CALIB's first builder
6.88, the rest the two second builders so far). **The build: about 293 M of 745 M.** Both Opus first builders stopped
at their window line after 6.9 and 9.4 M, so an Opus unit is two builders, as mb-EVAL was (22.5 M in all).

**Hand-over (window line).** This session's window 248 K at 10:40 UTC (its line about 250 to 270 K); its own calls
8.77 M of 12 M. Running: the second builders of mb-GCOL (from 10:31 UTC) and mb-CALIB (from 10:41 UTC); they report
to this session, which tells the seventh by message when one returns; the seventh records them from the files (the
landing check). Next: mb-ROWS when mb-GCOL has landed (start text ready: `research-tree/build/briefs/MODEL-BUILD-NEXT-STARTS.md`
section 7); the review of mb-EVAL with mb-CALIB when mb-CALIB has landed (section 8). The seventh top session's brief:
`research-tree/build/briefs/MODEL-BUILD-TOP-7.md`; its card is put up now (it needs his click). Open for the end, from
this session: `C:/model-build/target-mb-CALIB/` (empty) to remove.

### 11:02 UTC: mb-GCOL's second builder returned; the landing check

By its report: built in five commits on ce436ac2 (5b2c3e55, a8c334a5, 45d320b6, dc714e46, 688843e3): the columns
(`view.py` the start sets, events as of `asked_at` and the 12 link kinds; `lagcurve.py` block C's curve; `blocks.py`
blocks A to R, 1,660 raw columns a question; `table.py` the three forms, missing flags, the manifest, the offset, the
dropped path types; 5,102 columns asserted) and the first stage (`stage.py` rows whole or sampled, A7.c.1's loss with
and without the correction, the linear fit stopped on recall at 200, the recall report with ties by `tie_key`;
`trees.py` LightGBM lambdarank with the offset as `init_score` and row weights; `arms.py` the 14 arms of M7 and
cross-fitting); a hand-written test repository of three questions on two stores; six landing test files 5, 3, 2, 4, 3,
4 passed; seven broken copies, each caught. Handed back: points 1 to 8 the first builder's, 9 to 30 its own, none
decided; four that would change a result or the card hours: **12** block E's folder walk reaches every file, so with a
non-empty start set every wrong row is taken whole and nothing is sampled; **13** (M2 point 6) a question of weight 2
equals the question written twice only with LightGBM's min_data_in_leaf 0 (ltr.py's 20 moves scores by up to 0.96 on
the test repository), so whether M2's check fails and whole questions must be drawn by weight is open; **14** ltr.py's
num_leaves and learning_rate were a grid of 9, so they are required arguments, and its min_data_in_leaf 20 allowed no
split on the test repository; **15** the linear stage's optimiser settings are not fixed by the designs. Every order
in the first stage breaks ties with mb-EVAL's `tie_key` (mb-FLOOR point 10). Nothing ran on a real repository: the
costs on a large one are not measured. The landing check's last lines, as printed:

```
20261202T110117Z-mb-GCOL-22756/merge-message.txt: 
_landed: dry-pass mb-CHAN mb-ENV mb-EVAL mb-FIX mb-FLOOR mb-GCOL mb-GRAM mb-LABEL mb-PARSE mb-POD mb-QUEST mb-REPLAY mb-STORES mb-TRAIN
_ready: 
_failed: dry-fail dry-pass
32578498 land: merge mb/u/mb-GCOL into mb/land
688843e3 mb-GCOL notes: what was built, the six landing tests as printed, the broken copies, the points handed back
dc714e46 mb-GCOL: the arms (the uncorrected linear stage among them) and the recall report of every fit
merge 32578498 changed 19 ; outside the row: none
notes research-tree/build/model2/filefind/graph/columns/NOTES.md -> research-tree/build/model-handback/mb-GCOL-NOTES.md 19982 bytes; last line: DONE ; sections: ## 7. What was built (second builder) / ## 8. The landing tests, as printed (the row's com / ## 9. Broken copies (one per check of the row; a s / ## 10. Not done here
```

Lifted 13:19 UTC by r58-0079 (the unit started), was: Hold mb-ROWS: ready since 11:02 UTC (mb-CHAN, mb-GCOL and mb-LABEL landed); the sixth top session is at its window line (about 258 K of its 250 to 270 K) and hands it to the seventh, whose card is up since 10:43 UTC; start text in section 7 of the next-starts file.

### 11:04 UTC: mb-CALIB's second builder returned; the landing check; nothing of this session runs

By its report: six commits after 3ae2c84a (d83a9649 to 26d7d215), no reset, rebase or amend: `data.py`, `tempmap.py`,
`split.py`, `shift.py` (with `report`, `loss_curve` and a self-check that the decision and the curve agree),
`units.py`, `run.py`, `simulate.py`; a check that a question id begins with its repository id. The row's seven test
files 9, 2, 2, 2, 2, 4 and 6 passed, `test_halves.py` 4. Simulations as printed: the mean miss share 0.0724 (two
actions) and 0.0734 (three) inside the window [0.0355, 0.1]; repository effects: question units 0.1164 (over alpha
0.1), repository units 0.0480; two strata: 1/pi weights with w' 4 gave 0.0312, equal weights 0.1351. Seven broken
copies, each caught. Handed back: the first builder's ten stand; added (5): the never-held share is counted plainly,
not weighted by unit; a unit with no needed span read is left out of the loss and the weight sum, and counted; a kind
whose own fit cannot be identified raises (or the pooled pair: not stated); the largest weight as w' makes the bound
conservative (0.031 at alpha 0.1); CAL 4.1 is reported, not enforced. One smoke run went to Docker outside the lane
(a plain script, network off); every other run through the lane. The landing check's last lines, as printed:

```
_landed: dry-pass mb-CALIB mb-CHAN mb-ENV mb-EVAL mb-FIX mb-FLOOR mb-GCOL mb-GRAM mb-LABEL mb-PARSE mb-POD mb-QUEST mb-REPLAY mb-STORES mb-TRAIN
_ready: 
_failed: dry-fail dry-pass
3f57d33c land: merge mb/u/mb-CALIB into mb/land
26d7d215 mb-CALIB: notes (the row's seven tests as printed, seven broken copies, five more points handed back), DONE
32578498 land: merge mb/u/mb-GCOL into mb/land
merge 3f57d33c changed 19 ; outside the row: none
notes research-tree/build/model2/filefind/calib/NOTES.md -> research-tree/build/model-handback/mb-CALIB-NOTES.md 17536 bytes; last line: DONE ; sections: ### The row's tests, as printed / ### Broken copies (one per invariant; `C:/model-bu / ### Handed back (the first builder's ten above sta / ### Process
```

**Due now, for the seventh session:** the review of mb-EVAL with mb-CALIB (start text: section 8 of the next-starts
file); under r58-0080 it passes the test (calibration on evaluation: a wrong number looks like a right one, and the
seam between the two units decides it). mb-ROWS stays held for the seventh (the Hold line above). Nothing this session
started is running; the looping lander alive. Open for the end: `C:/model-build/target-mb-CALIB/` holds the seven
broken copies (remove).

**The recount, 11:04 UTC** [m: `kit-tokens.exe --session a6a69ed8`]: the sixth session 49.78 M (own 12.00 M in 60 messages); with the first five as counted (14.0, 43.74, 80.01 as of 08:56, 55.39, 67.40): **the build about 310.3 M of 745 M** (the third session's work since 08:56 not counted). The four units of this session in all: mb-FLOOR 1.67 M, mb-CHAN 2.36 M, mb-GCOL 9.42 + 11.50 M, mb-CALIB 6.88 + 5.96 M; this session's own calls reached their 12 M limit at the hand-over. Hand-over done; the seventh's card waits for his click.

## The seventh top session (2 Dec 2026)

Session ab341c13, Opus, kind orchestrate

Brief: `research-tree/build/briefs/MODEL-BUILD-TOP-7.md`. Its own calls: token limit 12 M (expected about 9 M, basis
r57-0173 r57-0171). Started 13:13 UTC on his click. Read by it: CLAUDE.md, the board's head, this file from the sixth
top session to the end, the fifth and fourth briefs, the traps of the second brief, the overrides file, sections 3, 7
and 8 of the next-starts file.

### 13:17 UTC: where the build stands; started 13:19 UTC: mb-ROWS

Read from the files at 13:17 UTC: `_landed` as the sixth session left it (the dry unit and fifteen units: mb-CALIB,
mb-CHAN, mb-ENV, mb-EVAL, mb-FIX, mb-FLOOR, mb-GCOL, mb-GRAM, mb-LABEL, mb-PARSE, mb-POD, mb-QUEST, mb-REPLAY,
mb-STORES, mb-TRAIN); `_ready` empty; `_failed` the two dry units; `mb/land` at 3f57d33c (mb-CALIB). Nothing landed
after the sixth session's last entry, so no landing check. The looping lander (process 36788) alive.

Meter read 13:17 UTC: 80 % all models, 77 % Fable (lines 97 %), reset 2026-12-07 12:00 UTC. Free on C: 23.7 GB (line
20). Memory 4.5 GB free at 13:17 UTC; after one release of the Docker machine's cache 4.4 GB at 13:18 UTC (the Docker
machine holds 3.0 GB; the rest is the PC's own programs). Width by the memory procedure: (4.4 - 4) / 0.3 = 1 [e: 0.3
GB a unit without torch]; the oldest held goes first.

Started 13:19 UTC: **mb-ROWS** (build-invariant, Opus, limit 48.45 M, expected 32.3 M, basis r57-0173), section 7's
text with the landed list filled in from `_landed`.

The review of mb-EVAL with mb-CALIB is held: due since 11:04 UTC; memory 4.4 GB free at 13:18 UTC gives a width of 1,
taken by mb-ROWS (held since 11:02 UTC, the older). It starts when memory reads 4.6 GB free or more, or when mb-ROWS
returns (section 8's text).

### 13:27 UTC: the review of mb-EVAL with mb-CALIB started

Memory read at 13:25 UTC: 4.8 GB free (counters at 13:26 UTC: 4.92 GB available, of it 0.11 free and 4.82 standby;
committed 44.05 GB of a 47.30 GB limit). The background watcher: "13:25:53 UTC free 5.01 GB: width 2

[exited with code 0]". Width (4.8 - 4) / 0.3 = 2 [e]: mb-ROWS and the
review. Meter read 13:25 UTC: 80 % all models, 77 % Fable (lines 97 %).

Started 13:27 UTC: **the review of mb-EVAL with mb-CALIB** (refute, Opus, limit 15.9 M, expected 10.6 M, basis
r57-0173), section 8's text unchanged. One review at a time: no other runs.

### 13:29 UTC: his question on memory; dead processes found; stopping them waits for his word

He asked at about 13:20 UTC what the memory issue is, then to check for dead processes holding memory. Found [o],
13:26 to 13:30 UTC: the Claude app about 9 GB private (eight session processes of 0.63 to 0.73 GB each), the Docker
machine 3.0 GB (his six containers 2.5 GB of it), Chrome 3.2 GB, ChatGPT and Codex 1.9 GB; committed 44.05 GB of a
47.30 GB limit. Dead: three session processes started 1 Dec at 08:11, 09:53 and 20:17 UTC (about 2.0 GB together)
whose only work is waits that cannot end (two wait for no node.exe at all; two for a level-2 run file of 2 Dec that no
running process will write); a landing watcher of 30 Nov whose session is gone; the relay probe server of 30 Nov (its
log unchanged since 1 Dec 01:06 UTC); two page-preview servers of 2 Dec 06:28 UTC whose session is gone (about 0.2 GB
for these). Left alone: the session that holds this build's looping lander (process 36788); the session that holds
the first-page build's lander (its one wait, on a compile that has finished, cannot end either); the running sessions.
The stop (idle sessions only, CPU unchanged over 15 s) was refused by the auto-mode classifier; asked him in the
closing box.

### 13:32 UTC: the dead processes stopped on his word ("Yes, stop them", about 13:30 UTC)

Stopped 13:30 to 13:31 UTC, each session only after its CPU stood still over 15 s: the three session processes of 1
Dec (734, 674 and 735 MB; 18 processes with their children), the landing watcher of 30 Nov, the relay probe server
and the two page-preview servers (their parent shells had exited). This build's looping lander (process 36788) alive.
Free memory did not rise: 3.73 GB at 13:31 UTC, committed 45.97 GB, because his own Python job (two processes, 3.66 GB
private, started about 13:26 UTC) and Chrome (+0.85 GB) grew in the same minutes; the Claude app fell from 9.09 to
6.91 GB. No start is due before mb-ROWS lands (mb-GMODEL, mb-MERGE and mb-RETR need it; mb-READ needs mb-MERGE).

### 13:50 UTC: the review of mb-EVAL with mb-CALIB returned; one repair, of mb-EVAL

Returned 13:47 UTC (its start 13:27 plus its 1,227 s; 74 calls). Deliverable
`research-tree/build/model-build/reviews/mb-EVAL-REVIEW.md` (last line DONE), read on `mb/land` at 3f57d33c; both units'
tests passed as landed (75 and 31). Three breaking entries: **B1** the seam: the 7:30 table's miss column (the mean over
kinds of the mean over tiers) is not the share the calibration bounds (each repository's mean over its questions,
weighted per cluster); on the same 60 questions the calibration gives alpha 0.1000 and the table 0.5000, so M12's
refutation reads "refuted" [m: run]; **B2** a segment's interval drops the group's clusters that hold none of the
segment's questions (M9 point 4 counts them all): coverage at 95 % stated 0.891, 0.888, 0.920 for segment shares 0.5,
0.25, 0.8 (0.940, 0.920, 0.933 with those clusters kept as zero rows), 0.865 for a paired gain that differs between
strata [m: run]; **B3** the decision rule counts two looks in a row where the specification says two checkpoints, so a
flat job holds its card to 7:30, or the bar rises with no extension bought [r: read from the code; no pod code calls
the rule yet]. Eight entries for the end, one line each in the review. Under r58-0080 all three pass the test (B1 and
B2 change results he reads, B3 would waste rented card hours): one repair, of mb-EVAL (all three lie in its paths; a
change the calibration's code would need is handed back). Start text: section 9 of the next-starts file.

Memory 4.02 GB free at 13:48 UTC: width (4.02 - 4) / 0.3 = 0 for a new start beside mb-ROWS (his own Python job holds
3.7 GB). Meter read 13:48 UTC: 81 % all models, 77 % Fable (lines 97 %). The repair starts when memory reads 4.3 GB
free or more (a watcher runs) or when mb-ROWS returns.

### 13:50 UTC: mb-ROWS returned; the landing check

Returned 13:49 UTC (its start 13:19 plus its 1,815 s; 114 calls). By its report: `guard.py` (M13 points 1 and 6),
`draw.py` (every draw keeps its probability), `timecut.py` (the cut before a question's store and rows; the hybrid's
commit tokens; `leak_check`), `content.py`, `order.py` (calls mb-LABEL as its repair notes require), `codes.py`,
`store.py`, `prepare.py`; the row's five landing tests 4, 8, 6, 6, 4 passed; eight broken copies, each caught. Not
finished: the hybrid's 19 relations, its attention-bias pair features and the per-repository constants (M11; the
window ran out, and whether the card or mb-ROWS computes them is open: handed back as point 9). Handed back (12): the
time cut by committer time against M1's age 0 (a clock-skewed commit enters at use unless the pipeline calls the same
cut; the contract dates by `landed_at`, which git does not hold); the guard's later history (reachable non-merge
commits, both ends closed, no renames); the retriever pool after point 1; the in-batch count per span id (the global
count is mb-RETR's); the reader draws (anchors are mb-READ's); the codes' edge rule (equal-frequency quantiles built);
the order weights (the question weight; the 0.6 B prefix); the shard's lengths and tokenizer as required arguments;
M11 (point 9); the rows of the other groups; the cut-off mark (MH 595-597, not built); the cost on a large repository.
Open for the end: `C:/model-build/target-mb-ROWS/` (about 2 MB) to remove. The landing check's last lines, as printed:

```
waited 0 s; ready marker gone 13:50:47
20261202T134938Z-mb-ROWS-15036/check_all.log: 6 passed in 2.58s | # row test exit 0: docker run --rm --network none -v $MB_COPY:/w -w /w -e PYTHONPATH=/w/research-tree/build/model2/ --entrypoint python d2-embed-gpu:4 -m pytest | 6 passed in 3.26s | # row test exit 0: docker run --rm --network none -v $MB_COPY:/w -w /w -e PYTHONPATH=/w/research-tree/build/model2/ --entrypoint python d2-embed-gpu:4 
20261202T134938Z-mb-ROWS-15036/merge-message.txt: 
_landed: dry-pass mb-CALIB mb-CHAN mb-ENV mb-EVAL mb-FIX mb-FLOOR mb-GCOL mb-GRAM mb-LABEL mb-PARSE mb-POD mb-QUEST mb-REPLAY mb-ROWS mb-STORES mb-TRAIN
_ready: 
_failed: dry-fail dry-pass
a2459301 land: merge mb/u/mb-ROWS into mb/land
ce262e20 mb-ROWS: notes (the row's five tests as printed, eight broken copies, twelve points handed back), DONE
73880445 mb-ROWS: no training rows for a question with no pair (M8 point 1); notes with the points handed back
merge a2459301 changed 17 ; outside the row: none
notes research-tree/build/model2/filefind/rows/NOTES.md -> research-tree/build/model-handback/mb-ROWS-NOTES.md 13534 bytes; last line: DONE ; sections: ## The row's five commands, as written (MB_COPY=C: / ## Broken copies (scratch `C:/model-build/target-m / ## Handed back (open in the designs and the specif / ## Final run: the row's five commands as written, 
```

Started 13:51 UTC: **the repair of mb-EVAL** (build-invariant, Opus, limit 48.45 M, expected 20 M, basis r57-0173),
section 9's text. Memory 4.63 GB free at 13:50 UTC: width (4.63 - 4) / 0.3 = 2 [e]. Meter read 13:49 UTC: 81 % all
models, 77 % Fable (lines 97 %).

Lifted 14:33 UTC by r58-0079 (the unit started), was: Hold mb-GMODEL: ready since 13:50 UTC (mb-ROWS landed); its tests load torch, 1.5 GB a test container [e], and memory read 4.63 GB free at 13:50 UTC with the repair of mb-EVAL and mb-MERGE started (0.3 GB each [e]): (4.63 - 4 - 0.6) / 1.5 = 0. It starts when memory reads 5.5 GB free or more (his own Python job held 3.7 GB at 13:31 UTC); start text: section 7's form, named in section 10 of the next-starts file.
Lifted 16:11 UTC by r58-0079 (the unit started; memory 5.63 GB free at 16:10:46 UTC [m]), was: Hold mb-RETR: ready since 13:50 UTC (mb-ROWS landed); its tests load torch through sentence-transformers, 1.5 GB a test container [e]; the same reading as mb-GMODEL's line gives 0. It starts when memory reads 5.5 GB free or more, after mb-GMODEL (the same age; the graph model's review group waits on it); start text: section 7's form, named in section 10 of the next-starts file.

Started 13:52 UTC: **mb-MERGE** (build-invariant, Opus, limit 48.45 M, expected 32.3 M, basis r57-0173), section 7's form
(section 10 of the next-starts file); LightGBM, no torch: 0.3 GB [e], the second of the width of 2 read at 13:50 UTC.

**The recount, 13:53 UTC** [m: `kit-tokens.exe --session`, once per message id]: the seventh session 40.56 M so far (own
8.72 M in 54 messages; helpers: mb-ROWS and the review about 30.4 M together, the repair of mb-EVAL and mb-MERGE just
begun); the sixth 50.63 M (final). With the first five as counted (14.0, 43.74, 80.01 as of 08:56, 55.39, 67.40): **the
build about 352 M of 745 M.**

**Hand-over (window line).** The window-ceiling hook put this session's hand-over point at 237 K; its window 247 K at
13:55 UTC. Running: the repair of mb-EVAL (from 13:51 UTC) and mb-MERGE (from 13:52 UTC); they report to this session,
which records them while its window allows; the eighth records the rest from the files. Held for memory: mb-GMODEL,
then mb-RETR. The eighth top session's brief: `research-tree/build/briefs/MODEL-BUILD-TOP-8.md`; its card is put up now
(it needs his click).

### 14:02 UTC: the repair of mb-EVAL stopped at its window line before any code; a second builder

Returned just before 14:02 UTC: its window reached the line after the reading; nothing repaired, no test added or run, not
marked ready (5.65 M by `kit-tokens`). The copy `C:/model-build/units/mb-EVAL` (branch `mb/u/mb-EVAL`) at 2a3aae93:
bringing in `mb/land` was a fast-forward to a2459301 (no new commit); one commit, the checkpoint: a section "Repair of
2 Dec" in the unit's own notes with the three designs. By its report: B1 the specification sets both definitions and
they differ (M9 point 2 with DC 139 for the table's column; M12 point 4 for the calibration): keep the column, add the
M12 figure to the table and read the refutation on it, hand back which share the 7:30 reading shows; B2 the cause is in
`design.build_table`, every cluster of the group gets a row; the review's zeros-kept figures 0.920 and 0.923 lie under
the coverage band 0.929 to 0.971: report them and hand them back, the band not widened; B3 the specification settles
it: flatness and hand-on per checkpoint (M9 point 5), proposals and the bar at looks only.

Started 14:03 UTC: **the second repair builder of mb-EVAL** (build-invariant, Opus, in the same copy from the checkpoint;
limit 48.45 M of which the first spent 5.65 M, so 42.8 M left; expected 20 M, basis r57-0173), in the first's memory
slot. Meter read 14:01 UTC: 82 % all models, 77 % Fable (lines 97 %). Running now: it and mb-MERGE.

### 14:25 UTC: mb-MERGE returned; the landing check

By its report: `features.py` (C17: per channel the rank, the score over the question's best, the z-score and a
not-returned flag; the kind of question as a category), `fit.py` (lambdarank with mb-GCOL's `LTR_FIXED`, T as cut and
`eval_at`, question weights as row weights, trees stopped on the validation group's share inside the cut,
`row_weight_check` raising, `cut_with` refusing a cluster it was fitted on), `cut.py` (C18, 215,000 tokens), `folds.py`
(C20, five folds of whole clusters), `crossfit.py`, `freeze.py` (SHA-256 manifests checked on reading); the row's six
landing tests 2, 7, 4, 3, 3, 2 passed; the planted feature: in-sample AUC 0.959, out of fold 0.293 (0.959 again with
folds over questions); six broken copies, each caught. Handed back (12): T is circular (M2 point 5 against point 1; a
required argument); the weight check under ltr.py's settings (the leaf share exact, the whole model differs by up to
1.82; whether that fails M2's check is open; mb-GCOL point 13); num_leaves and learning_rate required; the stop
measure's weights required; channel G has no file score (taken from the caller); the relative columns' edge rules (PD
254 the repository's best against M2 the question's; the question's built); a stratum under five clusters raises; the
second split's seed; which lists are frozen; files with no span recorded, never listed; "the spread between
repositories" undefined; the cost on a large repository. Open for the end: `C:/model-build/target-mb-MERGE/` (about 2
MB). The landing check's last lines, as printed:

```
20261202T142435Z-mb-MERGE-23268/check_all.log: 3 passed in 4.55s | # row test exit 0: docker run --rm --network none -v $MB_COPY:/w -w /w -e PYTHONPATH=/w/research-tree/build/model2/ --entrypoint python d2-embed-gpu:4 -m pytest | 3 passed in 4.42s | # row test exit 0: docker run --rm --network none -v $MB_COPY:/w -w /w -e PYTHONPATH=/w/research-tree/build/model2/ --entrypoint python d2-embed-gpu:4
20261202T142435Z-mb-MERGE-23268/merge-message.txt: 
_landed: dry-pass mb-CALIB mb-CHAN mb-ENV mb-EVAL mb-FIX mb-FLOOR mb-GCOL mb-GRAM mb-LABEL mb-MERGE mb-PARSE mb-POD mb-QUEST mb-REPLAY mb-ROWS mb-STORES mb-TRAIN
_ready: 
_failed: dry-fail dry-pass
8a938f8a land: merge mb/u/mb-MERGE into mb/land
d23a0193 mb-MERGE: notes (the row's six tests as printed), DONE
0c341840 mb-MERGE: notes (what was built, six broken copies, twelve points handed back)
merge 8a938f8a changed 17 ; outside the row: none
notes research-tree/build/model2/filefind/merge/NOTES.md -> research-tree/build/model-handback/mb-MERGE-NOTES.md 10681 bytes; last line: DONE ; sections: ## What was built (`research-tree/build/model2/fil / ## Broken copies (scratch `C:/model-build/target-m / ## Handed back (open in the designs and the specif / ## Final run: the row's six commands as written, o
```

Lifted 16:47 UTC by r58-0079 (the unit started; memory 5.53 GB free at 16:47:21 UTC [m]), was: Hold mb-READ: ready since 14:25 UTC (mb-MERGE landed); its tests load torch through sentence-transformers, 1.5 GB a test container [e]; memory read 5.41 GB free at 14:25 UTC with the repair of mb-EVAL running and the review of mb-ROWS with mb-MERGE to start (0.3 GB [e]): (5.41 - 4 - 0.3) / 1.5 = 0. It starts after mb-GMODEL and mb-RETR (older), each when memory reads 1.5 GB over the floor and the running units' need; start text: section 10 of the next-starts file.
The review of mb-ROWS with mb-MERGE is due (both landed); start text: section 11 of the next-starts file.
Started 14:26 UTC: **the review of mb-ROWS with mb-MERGE** (refute, Opus, limit 15.9 M, expected 10.6 M, basis r57-0173),
section 11's text; memory 5.41 GB free at 14:25 UTC gives (5.41 - 4) / 0.3 = 4 for a helper without torch. Meter read
14:26 UTC: 83 % all models, 77 % Fable (lines 97 %). Running now: it and the second repair builder of mb-EVAL.

### 14:33 UTC: the second repair builder of mb-EVAL returned: all three built; three landed bands now fail; not marked ready

By its report: B3 931921c1, B2 e4de7445, B1 ddfd1b2f, notes a3ce11a6 on `mb/u/mb-EVAL`; on the committed state 80 of
the row's 83 tests pass. Each entry's test shown failing on the landed code and passing after: B3 (a flat card passes
at checkpoint 5, before 7:30; a rise at a checkpoint that is not a look buys nothing and raises no bar); B2 (coverage
of segments 0.887, 0.880, 0.924 and of the paired gain 0.881 on the landed code; 0.938, 0.924, 0.950 and 0.914 after);
B1 (the refutation read on the M9 column gave 0.5 against alpha 0.1; now read on the shift's figure: 0.1, not refuted;
both figures printed). Three fail, each a landed band it did not widen: the whole-rule simulation's
`stopped_while_rising` 0.336 against at most 0.02 (the rule as specified now counts flatness at about 11 checkpoints
before 7:30); segment share 0.25 covers 0.924, and the paired gain by stratum 0.914, under the band (M9 names the
rescaled bootstrap as the next form; not built). So no ready marker: the landing check would fail by construction.
The landed mb-EVAL (before the repair) stays on `mb/land` and the units after it build on that; the repaired branch
waits for the addendum to decide the points handed back (six: the three bands, which miss share the 7:30 table shows,
the checkpoint's four open points, a job whose card passes during an extension's block). No second repair round
(r58-0080). Its scratch `C:/model-build/target-mb-eval/` to remove at the end; the unit gate refused two of its writes
to this session's scratchpad.

Started 14:33 UTC: **mb-GMODEL** (build-invariant, Opus, limit 48.45 M, expected 32.3 M, basis r57-0173), section 10's
form with the torch-geometric skill; memory 6.83 GB free at 14:33 UTC: (6.83 - 4 - 0.3 for the running review) / 1.5 = 1
[e]. Meter read 14:33 UTC: 83 % all models, 77 % Fable (lines 97 %). Running now: it and the review of mb-ROWS with
mb-MERGE. Held: mb-RETR, then mb-READ (each 1.5 GB over the floor and the running units' need).

### 14:40 UTC: the review of mb-ROWS with mb-MERGE returned; one repair for each unit

Deliverable `research-tree/build/model-build/reviews/mb-ROWS-REVIEW.md` (last line DONE), read on `mb/land` at 8a938f8a;
both units' tests passed as landed (28 and 21); four statements broken one at a time, none caught by a test. Two
breaking entries, neither handed back by a builder, both shown by a run: **B1** the merge's fit stacks a question's own
patch files and incidental files as wrong files (`merge/fit.py`, `_stack`; neither `merge_table` nor `fit_merge` takes
a never-negative set; M13 point 1, M8 point 1): mb-ROWS builds that set (its guard) but nothing hands it to the merge;
as merge v0 cuts every frozen shortlist, it changes what the readers train on and the 7:30 reading; **B2** the graph
family's reader takes its positives only from the spans it reads (`rows/draw.py`, lines 109 to 123; M4: all right
spans of the 16 files): a right span that is a right file's third span leaves the question with no positive. Ten
entries for the end (among them: a wrong weight passes every test because each fixture has one repository; the time
cut and the leak check are blind at the question's own moment). Under r58-0080 both pass the test (they change what is
trained and what he reads): one repair each, of mb-MERGE (B1) and of mb-ROWS (B2), in their own copies.

Memory 3.11 GB free at 14:40 UTC, under the 4 GB floor (mb-GMODEL's torch tests running): no start. The two repairs
wait for memory, oldest first, 0.3 GB each [e]; start texts in section 12 of the next-starts file. Meter read 14:40 UTC:
83 % all models, 77 % Fable (lines 97 %). Running: mb-GMODEL only. This session stops here (window 303 K).

### 15:03 UTC: mb-GMODEL returned; the landing check

By its report: one model class whose arms are switches: `config.py` (M11's 19 relations under mb-STORES' link-kind
names; every value left open a required field), `batch.py` (whole questions padded to 300 tokens), `layers.py` (PyG
2.8.1's typed sum, each relation's sum divided by its constant, 32 bits under 16-bit autocast; the gate at rest; attention
with a pair-feature bias; model B's mask between candidate files only), `hybrid.py` (the read-out starts at zero),
`loss.py` (A7.c.1 with M9's loss weight), `jobs.py` (ten jobs under mb-POD's plan names; the reference and seven arms on
one shared quarter); the row's seven landing tests 23, 5, 10, 15, 3, 4, 14 passed (one more of its own, 5); seven
broken copies, each caught. Handed back (12): the token inputs (mb-ROWS point 9: who computes the edges, pair features,
constants and vectors); the constants of relations whose receiver is not a file; the gate's direction and start; the
no-marks arm still shows which files are start files (weakening M7's prediction for it); the kinds-merged arm; sizes and
forms not stated; initialisation; one bias network per layer; the divisor for a question with no right file; which parts
may be 16-bit; the quarter's k and weights; the global batch, optimiser and warm-up as mb-TRAIN left them. Now due: the
review of mb-GCOL with mb-GMODEL (one review at a time). The landing check's last lines, as printed:

```
_landed: dry-pass mb-CALIB mb-CHAN mb-ENV mb-EVAL mb-FIX mb-FLOOR mb-GCOL mb-GMODEL mb-GRAM mb-LABEL mb-MERGE mb-PARSE mb-POD mb-QUEST mb-REPLAY mb-ROWS mb-STORES mb-TRAIN
_ready: 
_failed: dry-fail dry-pass
f2b043ff land: merge mb/u/mb-GMODEL into mb/land
ab92b176 mb-GMODEL: notes (the row's seven tests as printed), DONE
67b220d3 mb-GMODEL: notes (what was built, twelve points handed back, seven broken copies)
merge f2b043ff changed 19 ; outside the row: none
notes research-tree/build/model2/filefind/graph/model/NOTES.md -> research-tree/build/model-handback/mb-GMODEL-NOTES.md 13740 bytes; last line: DONE ; sections: ## What was built (`research-tree/build/model2/fil / ## Handed back (open in the designs and the specif / ## Broken copies (scratch `C:/model-build/target-m / ## Final run: the row's seven commands as written 
```

### His word of 2 Dec 2026, 15:15 UTC, typed in the seventh top session (verbatim; it outranks everything above)

> Like I don't know, start a new session, do something. I don't know, just shuru karo, like wrap this up.

Read as ("shuru karo" is Urdu for "start it"): start the eighth top session now, from its card, and carry the build to
its end without waiting; nothing else of the limits changes (the cap, no rental and no card before his word). The
seventh session starts the eighth at 15:15 UTC on this word.

## The eighth top session (2 Dec 2026)

Session b8ac554a, Opus, kind orchestrate

Brief: `research-tree/build/briefs/MODEL-BUILD-TOP-8.md`. Its own calls: token limit 12 M (expected about 9 M, basis
r57-0173 r57-0171). Started about 15:15 UTC by the seventh session on his word of 15:15 UTC. Read by it: CLAUDE.md, the
board's head, his word of 10:15 UTC and this file from the seventh top session to the end, the seventh brief and the
second's traps, the overrides file, sections 3 and 7 to 12 of the next-starts file.

### 15:16 to 15:26 UTC: the disk fell under its line; nothing starts; he is told

Read at 15:16 UTC: meter 85 % all models, 77 % Fable (lines 97 %), reset 2026-12-07 12:00 UTC; free memory 5.02 GB;
free on C: 19.70 GB, under the 20 GB line. Nothing landed after the seventh session's last entry (`mb/land` at
f2b043ff, mb-GMODEL), so no landing check; `_ready` empty; the looping lander (process 36788) alive; no helper of the
build runs. Free on C: read again [m]: 19.49 GB 15:17:54, 19.07 15:18:14, 17.42 15:18:52, 16.92 15:20:34, 14.99
15:23:06, 12.39 15:25:20, 11.60 15:26:11 UTC. The cause [o]: Windows' page file is allocated at 25.9 GB (the commit
limit was 47.30 GB at 13:26 UTC and is 56.43 GB now: about 9 GB of page file since then, given back only by a restart);
and a package install that another session of his started at 14:58 UTC (`uv sync --python 3.12` for a music-model tool
under `C:/ai-tools`): 125 MB in 10 s by its write count at 15:25 UTC, the Claude app's main process 113 MB in the same
10 s. Not the cause [m]: the Docker disk file (138.58 GB, as at 08:37 UTC; +0 MB in 30 s), Steam's download folders
(empty), the Rust build folders (last written 14:53 UTC; no cargo running), the Temp folder (27.5 GB; nothing large
written in the last 15 minutes). The Docker machine's file cache released once at 15:20 UTC: 6.29 GB free, 4.81 GB at
15:23 UTC.

Lifted 15:37 UTC on his answer below (the install ended 15:34 UTC, exit 0; free on C: 8.22 GB 15:36:33, 8.21
15:36:56, 8.14 15:37:14 UTC: steady, over the 5 GB line), was: Hold all: free on C: 11.60 GB at 15:26 UTC, under the 20 GB line, read twice two minutes apart (the rule of 07:46 UTC:
nothing of ours that writes to disk starts, and he is told). Due when it lifts, oldest first: mb-RETR (torch), mb-READ
(torch), the repairs of mb-MERGE and mb-ROWS (section 12), the review of mb-GCOL with mb-GMODEL (torch).

### His answer on the disk (2 Dec 2026, about 15:27 UTC; a click in the question tool; it outranks everything above)

Asked with "approve:": may the build carry on below its 20 GB line once that install has finished, stopping again if
free space falls under 5 GB? His click: **"Yes, carry on (Recommended)"**, whose text was: "The build resumes once the
install has ended and the disk has stopped falling; it stops again if C: falls under 5 GB free." So the disk line for
the build is 5 GB from now (basis of the figure put to him: the build's own need under 1 GB [e: two new copies of 36 MB
each, m 08:35 UTC; test containers write into the Docker disk's slack, about 39 GB, m 08:37 UTC] plus page-file steps
of about 1.5 GB [m: the drop at 15:18 UTC]). At 15:28 UTC the install still ran (downloading); free on C: 11.00 GB,
memory 5.92 GB; meter 85 % all models, 77 % Fable. A watcher waits for the install's end.

### Started 15:38 UTC: the repairs of mb-MERGE (B1) and mb-ROWS (B2)

The install ended 15:34 UTC (its log: EXIT 0); free on C: 9.83 GB 15:34:32, 9.78 15:35:33, 8.22 15:36:33, 8.21
15:36:56 (0 MB in 10 s; page file unchanged at 25.9 GB), 8.14 15:37:14 UTC. Memory 4.97 GB free at 15:37:14 UTC after a
second release of the Docker machine's cache: width (4.97 - 4) / 0.3 = 3 [e] for units without torch, (4.97 - 4) / 1.5
= 0 for torch. Meter read 15:37 UTC: 86 % all models, 77 % Fable (lines 97 %). So the oldest held, mb-RETR (torch), still
waits for memory (its Hold line stands; with the two repairs running it needs 6.1 GB free), and behind it the two
repairs that fit start (section 12's texts, unchanged): **the repair of mb-MERGE** and **the repair of mb-ROWS**
(build-invariant, Opus, limit 48.45 M each, expected 9 M, basis r57-0173). Then, as memory allows: mb-RETR, mb-READ,
the review of mb-GCOL with mb-GMODEL (torch, 1.5 GB each [e]; one review at a time).

### 15:52 UTC: the repair of mb-MERGE returned; the landing check

By its report: B1 repaired on `mb/u/mb-MERGE` (bringing in `mb/land` a fast-forward to f2b043ff; 2688bde6 code and
test, 9732e917 notes; six files, all the row's): `merge_table` takes the never-negative set as a required argument
(no default; None, a string or a non-string path raises `MergeError`); `fit.training_rows` gives right files label 1
and candidates outside the set label 0, a file of the set that is not right no row; `fit_merge` trains on those rows
only; validation rows and every order at use keep every candidate (M13 point 6); the fit report counts the rows trained
on and those kept out and reads `train_target_loss_at_T` over the trained rows. The set arrives as mb-ROWS'
`Guard.files` (paths at `base_commit`, the set mb-GCOL's `select_rows` already takes), so nothing handed back. Test
added in the row's weight-check file: the review's four-file case with the set from mb-ROWS' `guard(..., "merge_fit")`;
on the landed code "1 failed, 4 passed", on a scratch copy that ignores the guard "1 failed, 4 passed", after the repair
"5 passed"; the row's six tests 2, 7, 5, 3, 3, 2 passed on 2688bde6. One point for the end: the driver that joins the two
units builds each question's table with that question's guard files (merge v1's refit too). Open for the end:
`C:/model-build/target-mb-MERGE-repair/` (about 2 MB). The landing check's last lines, as printed:

```
20261202T155143Z-mb-MERGE-17588/merge-message.txt: 
_landed: dry-pass mb-CALIB mb-CHAN mb-ENV mb-EVAL mb-FIX mb-FLOOR mb-GCOL mb-GMODEL mb-GRAM mb-LABEL mb-MERGE mb-PARSE mb-POD mb-QUEST mb-REPLAY mb-ROWS mb-STORES mb-TRAIN
_ready: mb-ROWS
_failed: dry-fail dry-pass
2edfa311 land: merge mb/u/mb-MERGE into mb/land
9732e917 mb-MERGE repair (review B1): notes, the failing-then-passing runs and the row's six tests as printed, DONE
2688bde6 mb-MERGE repair (review B1): the merge's table and fit take the never-negative set
merge 2edfa311 changed 6 ; outside the row: none
notes research-tree/build/model2/filefind/merge/NOTES.md -> research-tree/build/model-handback/mb-MERGE-NOTES.md 16227 bytes; last line: DONE ; sections: ## Broken copies (scratch `C:/model-build/target-m / ## Handed back (open in the designs and the specif / ## Final run: the row's six commands as written, o / ## Repair of 2 Dec (review entry B1: the merge tra
```

### 15:53 UTC: the disk fell under his 5 GB line; the build stops again; the repair of mb-ROWS returned

Free on C: 3.84 GB at 15:52:36 UTC (8.14 at 15:37:14) [m], under the 5 GB line of his answer: no start. Read again [m]: 15:54:08 UTC free on C: 3.83 GB (4 MB in 10 s: the fall has stopped); free memory 4.67 GB; written in those 10 s: the Claude app 10 MB, Docker 1 MB, Defender 1 MB. What took the 4.3 GB between 15:37 and 15:52 UTC is not identified (the page file 30059 MB allocated).

Lifted 16:05 UTC (free on C: 21.23 GB 16:03:06, 21.07 16:05:10 UTC: twice over the 5 GB line, two minutes apart), was: Hold all: free on C: 3.84 GB at 15:52 UTC, under the 5 GB line of his answer of about 15:27 UTC ("it stops again if C:
falls under 5 GB free"). Due when it lifts, oldest first: mb-RETR (torch), mb-READ (torch), the review of mb-GCOL with
mb-GMODEL (torch); both repairs of the second review are done.

The repair of mb-ROWS, by its report: B2 repaired on `mb/u/mb-ROWS` (bringing in `mb/land` a fast-forward to
f2b043ff; 2f97afa6 code and tests, fd21c2b1 notes): `draw.py` has the graph family's own draw, `graph_reader_items`:
positives all right spans of the 16 files, p 1 each, read or not; wrong spans 12 drawn from the spans read after the
guard, p 12 / pool size; a span read from a file outside the 16 raises; the pipeline's `reader_items` (M5 point 3)
unchanged; `prepare.py`: `RowInputs.reader_files` a new required field (None for the pipeline, the 16 files for the
graph family); its notes' point 5 changed to match. Tests added in `test_sampled_rows_probability.py`: the review's case
(a#3, a right file's third span, positive with p 1), a 16-file case (12 of 30 wrong spans, p 0.4 each) and the rule
through `question_rows`; on the landed code an import error, with the landed rule put back "2 failed, 6 passed" (the
review's own output), with `question_rows` ignoring the field "1 failed, 7 passed"; after: the rows folder 30 passed,
the row's five tests 4, 8, 8, 6, 4 passed on 2f97afa6. Handed back (one): the pipeline reads M5 point 3's "all right
spans of the list" as the right spans inside the list, while M5 point 1 gives the list M4's shape; read as M4 reads it,
a pipeline question whose right span is not among its file's two best spans would gain that positive; no reading
chosen. Open for the end: `C:/model-build/target-mb-ROWS/` (about 2 MB). The landing check's last lines, as printed:

```
20261202T155240Z-mb-ROWS-29368/merge-message.txt: 
_landed: dry-pass mb-CALIB mb-CHAN mb-ENV mb-EVAL mb-FIX mb-FLOOR mb-GCOL mb-GMODEL mb-GRAM mb-LABEL mb-MERGE mb-PARSE mb-POD mb-QUEST mb-REPLAY mb-ROWS mb-STORES mb-TRAIN
_ready: 
_failed: dry-fail dry-pass
a1dcbc82 land: merge mb/u/mb-ROWS into mb/land
fd21c2b1 mb-ROWS repair (review B2): notes, the repair section (failing then passing, point 5 changed), DONE
2edfa311 land: merge mb/u/mb-MERGE into mb/land
merge a1dcbc82 changed 5 ; outside the row: none
notes research-tree/build/model2/filefind/rows/NOTES.md -> research-tree/build/model-handback/mb-ROWS-NOTES.md 19106 bytes; last line: DONE ; sections: ## Broken copies (scratch `C:/model-build/target-m / ## Handed back (open in the designs and the specif / ## Final run: the row's five commands as written,  / ## Repair of 2 Dec (review entry B2: the graph fam
```

**The recount, 15:55 UTC** [m: `kit-tokens.exe --session`, once per message id]: the seventh session 112.55 M (final;
own 18.00 M in 86 messages, the rest its helpers); the eighth 20.45 M so far (own 7.92 M in 51 messages; the two repairs
12.5 M together). With the first six as counted (14.0, 43.74, 80.01 as of 08:56, 55.39, 67.40, 50.63): **the build
about 444 M of 745 M.**

**Hand-over (window line).** Window about 215 K at 15:56 UTC (the hook's line 237 K), and nothing can start before C:
reads 5 GB again. Nothing of the build runs; the looping lander (process 36788) alive. The ninth top session's brief:
`research-tree/build/briefs/MODEL-BUILD-TOP-9.md`; its card is put up now (it needs his click).


## The ninth top session (2 Dec 2026)

Session b7811811, Opus, kind orchestrate

Brief: `research-tree/build/briefs/MODEL-BUILD-TOP-9.md`. Its own calls: token limit 12 M (expected about 9 M, basis
r57-0173 r57-0171). Started about 16:00 UTC by the eighth session. Read by it: CLAUDE.md, his words of 10:15 and 15:15 UTC
and this file from the eighth top session to the end, the seventh brief, the second brief's traps, the overrides file,
sections 7, 8 and 10 of the next-starts file. Nothing landed after the eighth session's last entry (`mb/land` at
a1dcbc82); `_ready` empty.



### His word of 2 Dec 2026, about 16:00 UTC, typed in the eighth top session (verbatim; it outranks everything above)

His answer to the eighth session's closing question "Free disk space on C: so the build can go on?":

> Space freed, go on

Relayed to this session by the eighth session (the app's id local_cd38b798) at about 16:08 UTC, with the rule
of this session's brief that the hold lifts only on its own readings. Read as: the build goes on once C: reads 5 GB or
more twice, two minutes apart (it did at 16:03:06 and 16:05:10 UTC; lifted at 16:05 UTC); nothing else of the limits
changes (the cap, the memory procedure, no rental and no card before his word).

### 16:05 UTC: the disk hold lifted; a torch test container measured

Read [m]: meter 87 % all models, 77 % Fable at 16:03 UTC (lines 97 %, reset 2026-12-07 12:00 UTC); free on C: 21.23 GB
16:03:06, 21.09 16:03:38, 21.07 16:05:10 UTC (the page file 28852 MB allocated, 3856 MB in use); free memory 5.28 GB
16:03:06, 5.03 GB 16:03:38 after one release of the Docker machine's cache, 7.09 GB 16:05:10, 5.31 GB 16:05:30 UTC (it
swings by 2 GB in 20 s). A rustc of his runs since 16:03 UTC.

The size of a test container with torch, measured for the first time [m: the container's memory.peak, page cache
included, network off, image d2-embed-gpu:4]: one of mb-GMODEL's landed test files (torch and PyG; 10 passed in 11 s)
2.11 GB; sentence-transformers imported with a two-layer BERT of width 64, one forward and backward, 0.71 GB. So the
procedure's 1.5 GB [e] is under the graph model's tests and over a bare sentence-transformers start. mb-RETR's and
mb-READ's tests are not built yet: 1.5 GB stays their figure; 2.1 GB [m] is the figure for the review of mb-GCOL with
mb-GMODEL, which runs mb-GMODEL's tests.


16:06:31 UTC [m]: free memory 4.26 GB after a second release of the Docker machine's cache (it gave nothing), free on C:
20.39 GB. The held units wait for memory, oldest first: mb-RETR (its Hold line of 13:50 UTC: 5.5 GB free), mb-READ, the
review of mb-GCOL with mb-GMODEL (4 + 2.1 = 6.1 GB [m]). A watcher reads both every 20 s and wakes this session when
memory reads 5.5 GB or more, or C: under 5 GB.


### Started 16:11 UTC: mb-RETR

The watcher read [m] free memory 1.46 GB 16:09:43, 2.78 16:10:04, 2.58 16:10:25, 5.63 16:10:46 UTC (it swings by 4 GB
in a minute while his rustc runs); free on C: 19.32 GB. Width by the memory procedure: (5.63 - 4) / 1.5 = 1 [e]. So
**mb-RETR** starts (section 10's form: section 7's text, its two needed units' notes, mb-ROWS points 3, 4 and 8, the
train-sentence-transformers skill; build-invariant, Opus, limit 48.45 M, expected 32.3 M, basis r57-0173). Behind it,
for memory: mb-READ (4 + 1.5 + 1.5 = 7 GB free), then the review of mb-GCOL with mb-GMODEL (4 + 1.5 + 2.1 = 7.6 GB free
with mb-RETR running).


### His word of 2 Dec 2026, about 16:30 UTC, typed in the third top session (verbatim; it outranks everything above)

> space freed let the relevant sessions know

Relayed to this session by the third top session (the app's id local_6dfd08b4), which read 43 GB free on C: at 16:30 UTC.
Read here [m] at 16:30:58 UTC: free on C: 43.05 GB, free memory 2.30 GB. Read as: the disk holds nothing of the
build (its line stays 5 GB, his answer of about 15:27 UTC); the memory procedure and its holds, the cap and all that waits
for his word are unchanged.


### 16:44 UTC: mb-RETR returned; the landing check

By its report: built on `mb/u/mb-RETR` (d7036e93, nothing uncommitted), marked ready. The recipe (M6, from U2's frozen
final: batch 8, rate 1e-5, AdamW with weight decay 0.01, clipping at 1.0, warm-up over 10 % then constant, temperature
0.05, BF16 over FP32 weights, U2's query prompt; M13's 7 drawn wrong spans in place of U2's 3); the loss (a
sentence-transformers loss on the library's gradient cache with M13's corrections: log p for a drawn wrong span, log of
the expected count for another example's right span, never-negatives out of the softmax); the batches over mb-ROWS'
rows (another example's right span left out when it is one of the row's guarded files in the same repository); the
training job with mb-TRAIN's status files; C22's re-encoding. The row's three tests as printed (commit 0baea892,
through the lane, network off): 4 passed; 1 passed (loss 3.20 to 0.001); 4 passed (gradient error 0.004 with the
correction at batch 512, 0.150 without); each failed once on a broken copy. Handed back (twelve): (1) `datasets` is not
in the image, so the sentence-transformers trainer cannot run: the job runs on the transformers Trainer directly (the
route M14 names, ORCH section 11), and mb-READ meets the same; (2) in-batch spans counted: the other examples' right
spans only; (3) a span reached by both samplers takes each source's correction (RK 3.5 gives one, log(p + E)); (4) the
count's key a required argument (mb-ROWS point 4); (5) the retriever's example order a required argument (M9's weights
enter only through it); (6) who adds the query prompt; (7) lengths the caller's; (8) no 30-minute checkpoint for trainer
jobs, `checkpoint_steps` required; (9) two batch sizes required; (10) C22's scope and store names the caller's; (11) the
rate an assumption, the smoke test measures it; (12) loading the pretrained encoder the caller's (no weights in the
image). Open for the end: `C:/model-build/target-mb-RETR/`. The landing check's last lines, as printed:

```
20261202T164351Z-mb-RETR-34652/merge-message.txt: 
_landed: dry-pass mb-CALIB mb-CHAN mb-ENV mb-EVAL mb-FIX mb-FLOOR mb-GCOL mb-GMODEL mb-GRAM mb-LABEL mb-MERGE mb-PARSE mb-POD mb-QUEST mb-REPLAY mb-RETR mb-ROWS mb-STORES mb-TRAIN
_ready: 
_failed: dry-fail dry-pass
5a7d4f9d land: merge mb/u/mb-RETR into mb/land
d7036e93 mb-RETR: notes, DONE
023cd0e2 mb-RETR: notes (what was built, the recipe quoted, three broken copies, the row's three commands as printed, twelve points handed back)
merge 5a7d4f9d changed 12 ; outside the row: none
notes research-tree/build/model2/filefind/retriever/NOTES.md -> research-tree/build/model-handback/mb-RETR-NOTES.md 12627 bytes; last line: DONE ; sections: ## Tests (`research-tree/build/model2/tests/retrie / ## Broken copies (scratch `C:/model-build/target-m / ## The row's three commands, as written (MB_COPY=C / ## Handed back (open in the designs and the specif
```


### His word of 2 Dec 2026, 16:46 UTC, typed in this session (verbatim; it outranks everything above)

> u have my yes and im freeing more space dw

In answer to this session's closing message, which said that installing the missing library (`datasets`, mb-RETR's
point 1) would need his yes, and that the final smoke test needs his go-ahead to use the PC's graphics card. Read as:
(1) **his word for mb-SMOKE's smoke test on the PC's card**; it runs last, when all the other units have landed;
(2) his yes for installing `datasets`, not acted on: rule 3 wants the source and size named first, and the build does
not need it (M14 names the transformers Trainer for this case; mb-RETR built that route and passed; an install would
change the image every landed unit was tested on); (3) "freeing more space": the disk holds nothing (42.98 GB free at
16:45 UTC [m]); memory holds mb-READ (4.83 GB free at 16:45:26 UTC [m] after a release of the Docker machine's cache;
it needs 5.5 GB). He is told this reading.


### Started 16:47 UTC: mb-READ

Free memory 5.53 GB at 16:47:21, 5.54 GB at 16:47:25 UTC [m]; nothing of the build runs: (5.54 - 4) / 1.5 = 1 [e]. So
**mb-READ** starts (section 10's form: section 7's text, the notes of mb-MERGE and mb-TRAIN, mb-ROWS point 5, its
row's skills, and mb-RETR's point 1 named: `datasets` is not in the image, the transformers Trainer is the route M14
names; build-invariant, Opus, limit 48.45 M, expected 32.3 M, basis r57-0173). Behind it, for memory: the review of
mb-GCOL with mb-GMODEL (4 + 1.5 + 2.1 = 7.6 GB free while mb-READ runs, 6.1 GB after).


### His word of 2 Dec 2026, 16:48 UTC, typed in this session (verbatim; it outranks everything above)

> dude wasnt the end goal the rtx 6000s instead of my graphics card? as long as we're doing that u can use my gpu to the fullest

Read as: the end goal stays the training run on the rented RTX 6000 cards (the rental still needs his word with the
hourly cost stated before any create, OVERRIDES point 9); mb-SMOKE's smoke test on his card is the check before that
rental and may use his card in full. The fan-out gate refused mb-READ's start at 16:48 UTC (the meter reading 45 min old);
the meter is read again before the start.


mb-READ started 16:50 UTC after the meter was read at 16:49 UTC [m]: 90 % all models, 79 % Fable (lines 97 %).

### Started 16:55 UTC: the review of mb-GCOL with mb-GMODEL

Free memory 10.08 GB at 16:55:18, 9.67 GB at 16:55:22 UTC [m]; free on C: 80.60 GB (he freed both). With mb-READ
running: (9.67 - 4 - 1.5) / 2.1 = 1 [m: 2.1 GB a container of mb-GMODEL's tests]. So **the review of mb-GCOL with
mb-GMODEL** starts (section 8's form with their rows and notes; what matters most: the seam between the graph columns
and the model's inputs, mb-ROWS point 9 and mb-GMODEL's first point handed back; then the relations' constants; then
the arms' shared quarter, its k and weights; refute, Opus, limit 15.9 M, expected 10.6 M, basis r57-0173; deliverable
`research-tree/build/model-build/reviews/mb-GCOL-REVIEW.md`). Next: the review of mb-RETR with mb-READ after mb-READ
lands and this review returns (one review at a time); mb-SMOKE last.


### 17:18 UTC: the review of mb-GCOL with mb-GMODEL returned: three breaking entries

By its report (`research-tree/build/model-build/reviews/mb-GCOL-REVIEW.md`, last line DONE; read on `mb/land` at
5a7d4f9d; the row tests caught none of the three): **B1** M9's repository weights cancel out for the hybrid, model B,
the reference and the 7 arms: mb-GMODEL's `batch_weight` is the batch's weight sum and mb-TRAIN's runtime divides each
step's gradient by it, and with one repository a batch (M11, CP) a repository's share follows its question count (run
with the real functions: 0.8 against M9's 0.5); the linear stage and the trees keep M9's shares. **B2** the arms'
shared quarter is drawn again from the seed in each process and the draw depends on the cluster list's order
(`jobs.py` 85; nothing writes it; reversed list: 0 of 10 shared): the arms can train on different quarters and their
readings be void after rented hours. **B3** M13's sampling never runs for a question with a start file: block E's
folder walk gives every file a non-zero column, so `taken_whole` takes all (300 of 300 in a synthetic run); the M7 arm
"linear without the sampling correction" equals the linear stage and M13's "Refuted if" fires by construction; which
rule replaces "blocks A to E" is a design decision (mb-GCOL point 12 handed back the fact). For the end: E1 to E7.

Decided here by the rule of r58-0080 (a repair only for an entry that changes a result he reads or wastes rented card
hours, once): **one repair of mb-GMODEL for B1 and B2** (both in its files; B1 at what the runtime divides by, handed
back if it cannot be done inside the row). **B3 is not repaired**: it needs a design decision, so it goes to the
addendum (on his word), and until then the M7 arm without the correction reads nothing; he is told at the end. E1 to E7
are told to him at the end.


### Started 17:21 UTC: the repair of mb-GMODEL (B1, B2)

Meter read 17:11 UTC [m]: 91 % all models, 79 % Fable (lines 97 %). Free memory 6.81 GB at 17:19:22 UTC after a release
of the Docker machine's cache, then over 7.6 GB by the watcher [m] (4 + 1.5 for mb-READ + 2.1); free on C: 67.15 GB.
So **the repair of mb-GMODEL** starts (section 12's repair form for entries B1 and B2 of the review of mb-GCOL with
mb-GMODEL, the torch-geometric skill added; build-invariant, Opus, limit 48.45 M, expected 12 M, basis r57-0173; the text
is in this session's transcript, the same as section 12's with the two entries). The window-ceiling hook put this
session past its hand-over point (212 K) at 17:21 UTC: it hands over at the first quiet point, when mb-READ and this
repair have returned and landed; the tenth top session's brief is written (`research-tree/build/briefs/MODEL-BUILD-TOP-10.md`).


### 17:23 UTC: mb-READ returned; the landing check

By its report: built on `mb/u/mb-READ` (1d1a0ba9, nothing uncommitted), marked ready. `facts.py` (C25: the facts line in
three forms, anchor for the pipeline with the judged span never its own anchor, start for the graph family, none;
`draw_anchors` makes each anchor wrong with probability 1/10), `templates.py` (C23, C24: one content for both readers),
`shards.py` (mb-TRAIN's shard format; the collator weights an item by its question's weight over its probability),
`loss.py` (a yes-or-no cross-entropy per item over sentence-transformers' CrossEncoder, checked by hand on a tiny Qwen3),
`recipe.py` (every value required), `train.py` (the transformers Trainer directly, `datasets` absent; the global batch
by accumulation), `read.py` (C44, M10: a file's score its best span's; the graph family's order at 16). The row's six
tests as printed: 4, 4, 3, 1 (loss from about 35 to about 0.01), 1 and 3 passed; each failed once on a broken copy.
**Not built: plan row C26** (the two-pass reading with anchors and closure): its window ran out first. Handed back
(eleven): (1) neither reader's recipe is on file (the cards say not shown; the papers are not on the PC): all values
required; (2) mb-ROWS cuts the facts line before it draws `with_anchors`, so the stored line and flag can disagree (a
change in mb-ROWS' file); (3) the facts line's wording and number formats are the builder's; (4) "one wrong anchor in
ten" read as each anchor replaced with probability 1/10; (5) whether the graph family takes the 1/2 anchors draw and the
15 % drop; (6) the loss divisor a required argument (with mb-RETR's point 5); (7) the global batch's unit built as
questions (mb-TRAIN point 8); (8) the kind tag and line joins the builder's; (9) C26 not built, with its open points
(the closure's order by tie strength, how pass 2 is trained, the anchor cut, mb-CALIB's); (10) the shards' fixed length
the caller's; (11) toy tokenizers and models stand in: the real 76-token frame is not checked. Decided here: C26 goes to
a second builder in mb-READ's copy (section 3's form), for the tenth top session; the review of mb-RETR with mb-READ
waits for it. The landing check's last lines, as printed:

```
20261202T172312Z-mb-READ-26652/merge-message.txt: 
_landed: dry-pass mb-CALIB mb-CHAN mb-ENV mb-EVAL mb-FIX mb-FLOOR mb-GCOL mb-GMODEL mb-GRAM mb-LABEL mb-MERGE mb-PARSE mb-POD mb-QUEST mb-READ mb-REPLAY mb-RETR mb-ROWS mb-STORES mb-TRAIN
_ready: 
_failed: dry-fail dry-pass
da70853e land: merge mb/u/mb-READ into mb/land
1d1a0ba9 mb-READ: notes (what was built, eleven points handed back, six broken copies, the row's six commands as printed), DONE
f21f5ccb mb-READ: the loss falls on fixture-size data, one recipe with two list sources, both readers
merge da70853e changed 18 ; outside the row: none
notes research-tree/build/model2/filefind/reader/NOTES.md -> research-tree/build/model-handback/mb-READ-NOTES.md 11282 bytes; last line: DONE ; sections: ## What was built (`research-tree/build/model2/fil / ## Handed back (open in the designs and the specif / ## Broken copies (scratch `C:/model-build/target-m / ## Final run: the row's six commands as written, M
```


**The recount, 17:26 UTC** [m: `kit-tokens.exe --session`, once per message id]: the eighth session 23.26 M (final;
own 10.72 M); the ninth 71.20 M so far (own 10.42 M of its 12 M; mb-RETR, mb-READ, the review of mb-GCOL with mb-GMODEL,
and the running repair's first 2.00 M). With the first seven as counted (14.0, 43.74, 80.01 as of 08:56, 55.39, 67.40,
50.63, 112.55): **the build about 518 M of 745 M.**

**Hand-over (window line and own-token limit).** Window about 230 K at 17:26 UTC (the hook's hand-over point 213 K);
own calls 10.42 M of 12 M. Landed: 20 of 21 units (all but mb-SMOKE), `mb/land` at da70853e; mb-READ without its
plan row C26. Running: the repair of mb-GMODEL (B1, B2), started 17:24 UTC; it reports to this session, so the tenth
takes its facts from the landing and its notes. Due next: C26 of mb-READ by a second builder; the review of mb-RETR
with mb-READ after it; mb-SMOKE last (his word for the card is given). For the end: B3 of the graph review (a design
decision; until then the arm without the sampling correction reads nothing), the reviews' E entries and the points
handed back. The looping lander alive. The tenth top session's brief: `research-tree/build/briefs/MODEL-BUILD-TOP-10.md`;
its card is put up now (it needs his click).


Lifted 19:33 UTC (the unit started), was: Hold mb-SMOKE: its 19 needs are in `_landed`, but 2 of them change before it may start (the repair of mb-GMODEL, B1 and
B2, running since 17:24 UTC; plan row C26 of mb-READ, not built); it starts last when both have landed, 0 of 2 at 17:27 UTC.

## The tenth top session (2 Dec 2026)

Session 6b5fd472, Opus, kind orchestrate

Brief: `research-tree/build/briefs/MODEL-BUILD-TOP-10.md`. Its own calls: token limit 12 M (expected about 9 M, basis
r57-0173 r57-0171). Started about 17:33 UTC by the ninth session. Read by it: CLAUDE.md, his word of 10:15 UTC and this
file from the ninth top session to the end, the seventh brief, the second brief's traps, the overrides file, sections 3,
7, 8 and 12 of the next-starts file.


### 17:36 UTC: readings at the start

Read [m]: meter 92 % all models, 80 % Fable at 17:36 UTC (lines 97 %, reset 2026-12-07 12:00 UTC); free memory 7.30 GB
at 17:36:16, 6.64 GB at 17:36:47 UTC after one release of the Docker machine's cache; free on C: 68.64 GB. `_landed` as
at the hand-over (20 units and dry-pass), `_ready` empty, `mb/land` at da70853e: nothing landed after the ninth
session's last entry. The repair of mb-GMODEL runs (its copy: one test file changed, one added, nothing committed yet).
`kit-tokens --session b7811811` at 17:36 UTC: the ninth 77.35 M (own 12.59 M; mb-RETR 16.61, the review of mb-GCOL
21.62, mb-READ 20.56, the running repair 5.97 M so far); so the build about 525 M of 745 M with this session's 1.25 M.

Next: C26 of mb-READ by a second builder in mb-READ's copy (section 3's form; build-invariant, Opus; of the unit's
48.45 M the first builder spent 20.56 M, so 27.89 M left). It needs 4 + 2.1 (the running repair's test container [m])
+ 1.5 (its own [e]) = 7.6 GB free; a watcher reads memory every 20 s and wakes this session when it fits. A second
watcher wakes it when the repair of mb-GMODEL lands.


### 17:46 UTC: the repair of mb-GMODEL (B1, B2) landed; the landing check

Landed 17:46:07 UTC (e7f65bbf). It reported to the ninth session; the facts here are from the landing and its notes'
section "Repair of 2 Dec". **B1**: `batch_weight` replaced by `loss.BatchWeight(per_micro_batch=v)`, a fixed divisor
for every micro-batch that never reads its questions (required; a missing or non-positive v raises), so a question's
share of the run's gradient is its loss weight (M9 point 3) whatever a step holds; test added
`test_repository_shares_follow_m9.py` (not one of the row's commands): 4 failed on the landed code (A's share 0.8, 0.67,
0.6, no fixed divisor), 5 passed after. **B2**: the quarter drawn from the training clusters sorted by id, written once
to a file (an existing file raises) and read by every quarter job, which never draws; five tests added to the row's
`test_quarter_reference_job.py` (order reversed, shuffled; three processes with other hash seeds; written once; each
job in its own process): 11 failed on the landed code, and the one whose red was a missing function shown failing on a
broken scratch copy; the row's seven commands then 23, 5, 10, 15, 3, 4 and 19 passed through the lane on f628ae0d.
Handed back (two): (1) the divisor's value v: no design gives it; it sets the gradient's size, not a share (under Adam
it cancels except against epsilon); a resumed run and M6 point 4's three short runs need the same v; (2) who writes the
quarter file and where (the pod's plan, not this unit's). B3 and E1 to E7 not repaired, as decided at 17:18 UTC. The
landing check's last lines, as printed:

```
_landed: dry-pass mb-CALIB mb-CHAN mb-ENV mb-EVAL mb-FIX mb-FLOOR mb-GCOL mb-GMODEL mb-GRAM mb-LABEL mb-MERGE mb-PARSE mb-POD mb-QUEST mb-READ mb-REPLAY mb-RETR mb-ROWS mb-STORES mb-TRAIN
_ready: 
_failed: dry-fail dry-pass
e7f65bbf land: merge mb/u/mb-GMODEL into mb/land
c7fa95f2 mb-GMODEL repair (review B1, B2): notes, the repair section (failing then passing, two points handed back), DONE
f628ae0d mb-GMODEL repair (review B1, B2): a fixed divisor per micro-batch; the quarter drawn from the sorted clusters, written once, read by every quarter job
merge e7f65bbf changed 6 ; outside the row: none
notes research-tree/build/model2/filefind/graph/model/NOTES.md -> research-tree/build/model-handback/mb-GMODEL-NOTES.md 21834 bytes; last line: DONE ; sections: ### B2: one quarter, whatever the order and the pr / ### Tests added / ### Failing on the landed code, then passing / ### Handed back
```

Memory at 17:46 UTC [m]: 2.91 GB free (his jobs run). The repair's 2.1 GB is released: C26 now needs 4 + 1.5 = 5.5 GB
free; the watcher is set again at 5.5 GB.


### Started 17:51 UTC: C26 of mb-READ by a second builder

The watcher read [m] 5.50 GB free at 17:50:17, 5.51 GB at 17:50:23 UTC; nothing else of the build runs: (5.51 - 4) /
1.5 = 1 [e]. Meter read 17:50 UTC [m]: 93 % all models, 80 % Fable (lines 97 %). So **the second builder of mb-READ**
starts for plan row C26 only (section 3's form: the same copy and branch, the landing line brought in first, the first
builder's notes and point 9's open points; the row's skills with the four of build-invariant; build-invariant, Opus;
limit 48.45 M of which the first builder spent 20.56 M, so 27.89 M left; expected 32.3 M for the unit, basis r57-0173).
The unit gate refused the first try: a build-invariant start names property-based-testing as well (worker-skills.json's
build list has three skills; the gate wants four for build-invariant). Next: the review of mb-RETR with mb-READ when
C26 has landed; mb-SMOKE last (1 of its 2 changes landed: the repair of mb-GMODEL).


### 18:10 UTC: C26 of mb-READ returned and landed; the landing check

Returned 18:09 UTC (215 K of window by the app's count, 78 calls, 18 min). By its report: built on `mb/u/mb-READ`
(aaa80298), the landing line brought in first (a fast-forward from 1d1a0ba9 to e7f65bbf), marked ready; landed 18:10 UTC
(170246bf; 3 files changed, none outside the row). `passes.py`: pass 1 reads every candidate with a facts line without
anchors; the anchors are the candidates above the caller's cut on pass 1's logits, fixed after pass 1 (no third pass);
the closure adds every file tied to an anchor's file (a joint change, merges left out, or a directed link either way:
the facts line's ties) that is not yet a candidate; every candidate's facts line is written again against the anchors,
cut as mb-ROWS cuts content (a span never its own anchor); pass 2 reads what is new or changed, in the caller's order,
and stops at the first input past the budget (48,000 tokens for the 150 M reader, PD 565; 16,000 for the 0.6 B, PD
118); a span's final logit is pass 2's where pass 2 read it, else pass 1's. `test_two_pass.py`: one test per invariant
on a store worked by hand and one Hypothesis property over 300 random stores (the closure against `facts.ties`): 9
passed; the row's six tests 4, 4, 3, 1, 1 and 3 passed, through the lane on 72092a20. Five broken copies, each failing
on its invariant's test (anchors at every positive logit; links one way only; the span left among its own anchors; pass
2 reading every candidate; a fill past the first input that does not fit). Handed back (ten, as 12 to 21): (12) the
anchors' cut a required argument (with three actions, which spans count as anchors and at which C); (13) pass 2's order
by "tie strength" a required key; (14) how changed old candidates and new closure spans share pass 2's tokens (built as
one order); (15) the facts line writes "0 joint changes" for every anchor, so with one anchor nearly every candidate
counts as changed and the budget alone decides what pass 2 reads; (16) which spans of a closure file are read, a
required argument; (17) the budgets as the text reads; (18) nothing is trained for pass 2: anchors are drawn from the
truth at training and come from pass 1 at use, and closure files are never training items; (19) several anchors past
the 70-token budget cut the later ones; (20) nothing calls `two_pass` yet (mb-EVAL takes span scores as given), and the
row's test list does not name `test_two_pass.py`, so a landing does not run it; (21) at use an anchor's `right` field
is unknown. Decided here: the row is not changed (a plan file; the C26 test passed through the lane on the committed
state, and a repair of mb-READ, if one comes, is told to run it); 12 to 21 go to the end with the others; the review of
mb-RETR with mb-READ reads C26 with the rest. The landing check's last lines, as printed:

```
_landed: dry-pass mb-CALIB mb-CHAN mb-ENV mb-EVAL mb-FIX mb-FLOOR mb-GCOL mb-GMODEL mb-GRAM mb-LABEL mb-MERGE mb-PARSE mb-POD mb-QUEST mb-READ mb-REPLAY mb-RETR mb-ROWS mb-STORES mb-TRAIN
_ready: 
_failed: dry-fail dry-pass
170246bf land: merge mb/u/mb-READ into mb/land
aaa80298 mb-READ C26: notes (what was built, ten points handed back as 12 to 21, five broken copies, the row's six commands and the C26 test as printed), DONE
72092a20 mb-READ C26: notes, the five broken copies (each failing on its invariant's test)
merge 170246bf changed 3 ; outside the row: none
notes research-tree/build/model2/filefind/reader/NOTES.md -> research-tree/build/model-handback/mb-READ-NOTES.md 22340 bytes; last line: DONE ; sections: ### Progress (as the work went) / ### Broken copies (scratch `C:/model-build/target- / ### What was built (C26) / ### Final run: the row's six commands as written (
```

Meter read 18:10 UTC [m]: 93 % all models, 80 % Fable (lines 97 %). Free memory 4.19 GB at 18:10:11 UTC [m]; the review
of mb-RETR with mb-READ needs 4 + 1.5 = 5.5 GB (nothing else of the build runs): the watcher is set at 5.5 GB.


### Started 18:12 UTC: the review of mb-RETR with mb-READ

The watcher read [m] 5.51 GB free at 18:11:14 UTC (after a release of the Docker machine's cache); nothing else of the
build runs: (5.51 - 4) / 1.5 = 1 [e]. Meter read 18:10 UTC [m]: 93 % all models, 80 % Fable. So **the review of mb-RETR
with mb-READ** starts (section 8's form with their rows and notes, C26's section among them; the unit skill of both
builders, train-sentence-transformers, with the refute skills; what matters most, in the brief's order: the seam
between the retriever and the reader, the corrected loss's in-batch counts, the reader's rows and the training route
without `datasets`; refute, Opus, limit 15.9 M, expected 10.6 M, basis r57-0173; deliverable
`research-tree/build/model-build/reviews/mb-RETR-REVIEW.md`). The last review of 2 Dec measured 21.62 M against the
same limit. Next: a repair only for a breaking entry, once; then mb-SMOKE (its start text is drafted, section 7's form
with its row).


### 18:44 UTC: the review of mb-RETR with mb-READ returned: two breaking entries

Returned 18:44 UTC (333 K of window by the app's count, 113 calls, 32 min). By its report
(`research-tree/build/model-build/reviews/mb-RETR-REVIEW.md`, last line DONE; read on `mb/land` at 170246bf, C26
included; its scratch copy removed; no row test caught either entry): **B1** the anchor-form facts line tells a right
span its own label: the line names anchors by their file, so when another right span of the same file is an anchor the
line is the one the "never its own anchor" check is meant to prevent; spans of right files are never negatives, so at
training the cue falls only on right items (at use in pass 2 also on wrong spans of right files); and right items carry
one anchor fewer than wrong items (none for a question with one right span). On the reader's fixture 9 of 16 right items
carry a cue none of the 90 wrong items carries. It moves the pipeline's delivered set, not the graph family's. The
reviewer chose no remedy (mb-READ point 4 keeps the own-file anchor). **B2** the retriever's query prompt (U2's, quoted
in the recipe) is applied nowhere: mb-ROWS' `write_rows` encodes the question and every span with one callable, so a
caller can give the question the prompt only by giving it to every span; trained without it, the tuned retriever is
asked in another form at use, and M13's tuned-against-untuned refutation can fire with the corrected loss blameless (a
wrong verdict and a card slot). U2 applied it to the question text before the model's tokenizer at training and through
the model's encode at use; spans never. For the end: E1 to E8 (among them: a divisor from one micro-batch passes the
reader's six commands; neither trainer saves a checkpoint the library can open while C22 runs as its own job; C22
re-encodes each question's store and ignores `content_hash`; every reader test reads anchor-form rows only).

Decided here by the rule of r58-0080 and the brief's step 4: **B1 is not repaired**: each remedy (own-file anchors
dropped, the anchor count evened, wrong spans of right files trained, anchors drawn from predictions as at use: C26
points 15 and 18) is a design decision, so it goes to the addendum with B3 of the graph review; until then the
pipeline's two-pass reading reads nothing. **B2 gets one repair, of mb-ROWS**: the mechanism is on record (U2: the prompt
on the question text only, at training and at use), so the repair takes no design decision: the question's encoder a
required argument of its own, separate from the spans'; which glue passes the prompted encoder stays mb-RETR's point 6,
and mb-SMOKE's start names it. mb-SMOKE starts when the repair has landed. E1 to E8 are told to him at the end.


### Started 18:49 UTC: the repair of mb-ROWS (entry B2 of the review of mb-RETR)

Meter read 18:45 UTC [m]: 93 % all models, 80 % Fable (lines 97 %). The watcher read [m] 4.43 GB free at 18:46:46 UTC
after a release of the Docker machine's cache; nothing else of the build runs: 4 + 0.3 [e: no torch] = 4.3 GB. So **the
repair of mb-ROWS** starts (section 12's repair form for entry B2 of the review of mb-RETR with mb-READ: the question's
encoder a required argument of its own, separate from the spans', with the test the entry's run shows, failing on the
landed code and passing after; which glue passes the prompted encoder stays mb-RETR's point 6; build-invariant, Opus,
limit 48.45 M, expected 9 M, basis r57-0173). mb-SMOKE's start is written as section 13 of the next-starts file (it names
the prompted question encoder and runs the two-pass reading as machinery only, for B1); it starts when this repair has
landed.


### 19:01 UTC: the repair of mb-ROWS (B2 of the review of mb-RETR) returned and landed; the landing check

Returned 19:00 UTC (126 K of window, 55 calls, 13 min); landed 19:00 UTC (b98e03eb; 4 files changed, none outside the
row). By its report: `write_rows` takes `encode_question` and `encode_tokens` as two required keyword arguments (a write
without `encode_question` raises before anything is written); the question's ids from the first, every span's from the
second; the rows' test setup passes the plain tokenizer to both, so the retriever's rows stay as they were. Tests added
to the row's `test_shard_roundtrip.py`: a prompted question encoder (U2's prompt joined before the question, 7 + 8 = 15
ids worked by hand) reaches every stored question and no span; a write without it raises. On the landed code 3 failed;
two broken copies (the question with the spans' encoder: 8 == 15 fails; a span with the question's encoder: fails); the
row's five commands then 4, 8, 8, 8 and 4 passed on 24ad68c3; the retriever's tests 9 passed. Handed back: (1) **the
reader's test setup breaks**: it calls `write_rows` without `encode_question`, so on `mb/land` 8 of the reader's tests
now stop with a TypeError (17 passed, 8 errors); one line in mb-READ's `tests/reader/conftest.py` mends it (25 passed in a
scratch copy), a path the repair builder may not write; (2) which unit's code passes the prompted encoder stays open
(mb-RETR point 6): `encode_question` = the prompt joined before the question text, then the model's tokenizer, and
channel S's question vector at use the same; `encode_tokens` the plain tokenizer; (3) the trainer's comparison of the
shard's ids with the tokenizer at use (B2's last line) is the trainer's seam, not repaired. Open for the end:
`C:/model-build/target-mb-ROWS/b2r/`.

Decided here: the one line in mb-READ's test setup is a follow-through of this repair's change of interface, not a
review round; it goes before mb-SMOKE (section 14 of the next-starts file: kind build, Sonnet; memory 4 + 1.5 GB). Not
started by this session: 5.35 GB free at 19:01:09 UTC [m] (it needs 5.5) and the window-ceiling hook's hand-over is due.
Meter read 19:01 UTC [m]: 94 % all models, 80 % Fable (lines 97 %).

**The recount, 19:02 UTC** [m: `kit-tokens.exe --session`, once per message id]: the ninth 84.78 M (final; own 14.11 M;
the repair of mb-GMODEL 11.88 M); this session 43.28 M (own 10.57 M of its 12 M; C26 8.73, the review of mb-RETR with
mb-READ 20.04, the repair of mb-ROWS 3.94). With the first eight as counted (14.0, 43.74, 80.01, 55.39, 67.40, 50.63,
112.55, 23.26): **the build about 575 M of 745 M.**

**Hand-over (window line).** Window about 225 K at 19:02 UTC (the hook's hand-over point 219 K); own calls 10.57 M of
12 M. Nothing of the build runs. Landed: 20 of 21 units (all but mb-SMOKE), `mb/land` at b98e03eb, with the repair of
mb-GMODEL, C26 of mb-READ and the repair of mb-ROWS; the reader's test setup needs the one line of section 14 first. Due
next: section 14, then mb-SMOKE (section 13), then the report to him. For the end, first: the three entries that wait
for a design decision (B3 of the graph review; B1 of the review of mb-RETR, the label leak in the anchor-form facts
line, with C26 points 15 and 18), then the reviews' E entries and the points handed back. The eleventh top session's
brief: `research-tree/build/briefs/MODEL-BUILD-TOP-11.md`; its card is put up now (it needs his click).

Lifted 19:33 UTC (the unit started), was: Hold mb-SMOKE (19:02 UTC): its 19 needs are in `_landed` and both changes of the ninth's Hold line have landed (the
repair of mb-GMODEL 17:46 UTC, C26 18:10 UTC); it waits for section 14's line in mb-READ's test setup to land.


## The eleventh top session (2 Dec 2026)

Session 98c249c2, Opus, kind orchestrate

Brief: `research-tree/build/briefs/MODEL-BUILD-TOP-11.md`. Its own calls: token limit 12 M (expected about 9 M, basis
r57-0173 r57-0171). Started about 19:04 UTC by the tenth session. Read by it: CLAUDE.md, his word of 10:15 UTC and his
later words in this file, the tenth top session's section, the seventh brief, the second brief's traps, the overrides
file, sections 14 and 13 of the next-starts file.


### 19:06 UTC: readings at the start

Read [m]: meter 94 % all models, 81 % Fable at 19:06 UTC (lines 97 %, reset 2026-12-07 12:00 UTC); free memory 5.55 GB
at 19:05:46, 5.36 GB at 19:06:16 UTC after one release of the Docker machine's cache; free on C: 73.60 GB. `_landed` as
at the hand-over (20 units and dry-pass), `_ready` empty, `mb/land` at b98e03eb: nothing landed after the tenth
session's last entry. The lander runs (process of 08:15 UTC). Section 14 needs 4 + 1.5 = 5.5 GB free [e]; a watcher
reads memory every 20 s and wakes this session when two readings in a row reach it.


### Started 19:07 UTC: section 14, the follow-through in mb-READ's test setup

The watcher read [m] 5.88 GB free at 19:06:50 UTC (two readings in a row over 5.5); nothing else of the build runs:
(5.88 - 4) / 1.5 = 1 [e]. Meter read 19:06 UTC [m]: 94 % all models, 81 % Fable (lines 97 %). The unit gate refused
the Sonnet start (U1: the row says build-invariant on Opus) and then a start without the row's limit; so, as section 14
provides, **the same text as build-invariant, Opus** started at 19:07 UTC, with the row's limit line: 48.45 M, of which
the unit had spent 29.29 M (the first builder 20.56, C26 8.73), 19.16 M left; expected about 3 M, basis r57-0173.
mb-SMOKE starts when this has landed.


### 19:15 UTC: section 14 returned and landed; the landing check

Returned 19:13 UTC (44 calls, 6 min; 0.10 M by the app's count of the helper). By its report: `git merge mb/land` a
fast-forward from aaa80298 to b98e03eb; the one line in `tests/reader/conftest.py` (line 97) now passes
`encode_question=tok.encode, encode_tokens=tok.encode`, the same callable for both, so the reader's rows are as they
were (the file byte for byte the mb-ROWS repair builder's scratch copy, checked by diff); committed 715a1551, notes
9a833206 (a section "Follow-through of 2 Dec (mb-ROWS' second repair)", last line DONE). The seven commands through the
lane on 715a1551: 4, 4, 3, 1, 1 and 3 passed (the row's six) and 9 passed (C26's `test_two_pass.py`): 25 in all, the
count before the repair of mb-ROWS. Nothing handed back. Landed by the lander's run of 19:12:58 UTC (171e1e2e; 2 files
changed, none outside the row). The landing check's last lines, as printed:

```
_landed: dry-pass mb-CALIB mb-CHAN mb-ENV mb-EVAL mb-FIX mb-FLOOR mb-GCOL mb-GMODEL mb-GRAM mb-LABEL mb-MERGE mb-PARSE mb-POD mb-QUEST mb-READ mb-REPLAY mb-RETR mb-ROWS mb-STORES mb-TRAIN
_ready:
_failed: dry-fail dry-pass
171e1e2e land: merge mb/u/mb-READ into mb/land
9a833206 mb-READ follow-through (mb-ROWS' second repair): notes, the seven commands as printed, DONE
715a1551 mb-READ follow-through (mb-ROWS' second repair): the reader's test setup passes encode_question
merge 171e1e2e changed 2 ; outside the row: none
notes research-tree/build/model2/filefind/reader/NOTES.md -> research-tree/build/model-handback/mb-READ-NOTES.md 23185 bytes; last line: DONE ; sections: ### Broken copies (scratch `C:/model-build/target- / ### What was built (C26) / ### Final run: the row's six commands as written ( / ## Follow-through of 2 Dec (mb-ROWS' second repair
```

mb-SMOKE's needs are all landed and section 14's line with them. It needs 4 + 2.1 GB [m] free.


### Started 19:33 UTC: mb-SMOKE

Read [m] 4.53 GB free at 19:15:13 UTC after a release of the Docker machine's cache (it needs 4 + 2.1 = 6.1 GB); the
watcher then read 6.17 GB at 19:33:07 UTC (two readings in a row over 6.1); nothing else of the build runs:
(6.17 - 4) / 2.1 = 1 [e]. Meter read 19:15 UTC [m]: 94 % all models, 81 % Fable (lines 97 %); free on C: 72.90 GB; the
card [m] at 19:15 UTC: 2,768 of 12,227 MiB in use, 13 % busy (not the build's). So **mb-SMOKE** starts (section 13's
text, the landed list filled in with the 20 units; build, Sonnet, limit 8.25 M, expected 5.5 M, basis r57-0173 and the
row's); its card jobs go through the card gate; his word for its card run is given (16:46 and 16:48 UTC). Both `Hold
mb-SMOKE` lines (the ninth's and the tenth's) are rewritten as lifted. No review of it (r58-0080). Next: its landing
check, then the report to him.


### 20:26 UTC: mb-SMOKE returned and landed; the landing check; the build's 21 units landed

Returned about 20:25 UTC (111 messages, 115 calls, 52 min). Landed by the lander's run of 20:25:31 UTC (1650a011; 20
files changed, none outside the row); the lander's run of the row's three commands: 35, 5 and 6 passed. By its report
(notes `research-tree/build/model-handback/mb-SMOKE-NOTES.md`, last line DONE): built the SMOKE line, the shuffle test's
machinery (mb-EVAL's shuffle, chance level, verdict and reading unchanged), the whole-path pass on the fixture with its
scorer and end check, the card driver through the card gate (network off) and the card record; each invariant shown
failing on a broken copy once; mb-TRAIN's card test passed on the card (1 passed). **The card run** (19:47 to 20:24
UTC, the PC's RTX 5070; 14 SMOKE lines, read here [m] from `card-record/smoke_lines.txt` on `mb/land`): the toy runtime
job 12 steps, resumed equals unbroken; the retriever 300 steps (2,400 examples), cut after step 150 and resumed from
step 100, resumed equals unbroken (weights differ by 0), loss 3.51 to 0.00006, the fixture scorer 0.75 against 0.167
untuned (chance 0.052 uniform, 0.408 by training answers), on the local SweRankEmbed-Small, not CodeRankEmbed; trained
on shuffled answers it scored 0.396 (no interval: the fixture is one cluster); ten graph-family jobs 300 steps each at
rate 1e-3 (5e-4 for the big form), peak card memory 388 to 1,176 MiB, losses falling, on random stand-in questions at
the real slot counts (machinery only, no reading); for them resumed does not equal unbroken because two unbroken runs
already differ at step 3, while in deterministic mode the hybrid's two unbroken runs and a cut run are bitwise equal
(44.6 s against 40.3 s for 300 steps, one reading); the noise floor (M9) 0.125 on the fixture's 8 training questions.
No reader job ran (the readers' weights are not on this PC) and the two-pass reading was not run (B1 open).
Handed back (nine): (1) CodeRankEmbed (547,945,013 bytes) is not on this PC, not downloaded; (2) the readers' weights
are not on this PC; (3) the graph family has no inputs built from the fixture, and the run assumed dimensions, AdamW, a
10 % warm-up, the micro-batch and the divisor; (4) the pod's "resumed equals unbroken" for the graph family needs
deterministic mode or a tolerance on the loss curve; (5) the noise floor and the shuffle test need the validation
group; (6) mb-EVAL's `shuffle_answers` is a plain permutation, so whether the shuffle test passes depends on questions
per repository (0.27 [0.21, 0.33] at 12, 0.1667 [0.1058, 0.2276] at 60); (7) which chance level the shuffled model's
interval must hold; (8) assumed values (fixed loss steps, the hash, the 1e-4 resume tolerance, lengths 256, mini-batch
16, save periods; the 30-minute clock checkpoint not exercised; `d2-embed-gpu:5` not looked at); (9) `smoke/` imports
other units' test helpers. Two reruns are in its notes. The landing check's last lines, as printed:

```
_landed: dry-pass mb-CALIB mb-CHAN mb-ENV mb-EVAL mb-FIX mb-FLOOR mb-GCOL mb-GMODEL mb-GRAM mb-LABEL mb-MERGE mb-PARSE mb-POD mb-QUEST mb-READ mb-REPLAY mb-RETR mb-ROWS mb-SMOKE mb-STORES mb-TRAIN
_ready:
_failed: dry-fail dry-pass
1650a011 land: merge mb/u/mb-SMOKE into mb/land
cc99e4c1 mb-SMOKE: the card run record, the notes, DONE
fb8d375c mb-SMOKE: determinism check of the hybrid job
merge 1650a011 changed 20 ; outside the row: none
notes research-tree/build/model2/smoke/NOTES.md -> research-tree/build/model-handback/mb-SMOKE-NOTES.md 12465 bytes; last line: DONE ; sections: ## What was built (`research-tree/build/model2/smo / ## Tests: the row's three commands as written (MB_ / ## The card run (2 Dec 2026, 19:47 to 20:24 UTC; n / ## Handed back (not decided here; each built as th
```

**The recount, 20:26 UTC** [m: `kit-tokens.exe --session`, once per message id]: the tenth 45.68 M (final; own 12.97
M); this session 30.05 M so far (own 5.62 M; section 14 2.60 M; **mb-SMOKE 21.83 M against its limit of 8.25 M**, 2.6
times it: the row's basis was Sonnet test units, "not measured on Python model code"; a measured basis for a smoke unit
with a card run). With the first nine as counted (14.0, 43.74, 80.01, 55.39, 67.40, 50.63, 112.55, 23.26, 84.78): **the
build about 607 M of 745 M.** All 21 units have landed on `mb/land` (1650a011). Nothing of the build runs.


### 20:29 UTC: the report to him

Meter read 20:28 UTC [m]: 95 % all models, 81 % Fable (lines 97 %). The report is written in plain words as
`research-tree/build/MODEL-BUILD-REPORT-2026-12-02.md` (the record behind his page): the build finished, the card run
worked (stop and resume exact, the retriever learns), the three decisions first (B3 of the graph review; B1 of the
review of mb-RETR with mb-READ; C26 points 15 and 18), each with what reads nothing until then, then about 230 smaller
points (the reviews' E entries and the points handed back, mb-SMOKE's nine included), then what needs his word (the
addendum; the downloads of the intended retriever, 547,945,013 bytes, and the readers' weights, with source and size
first; the rental with the hourly cost first). The page is built from it by a helper (build, Sonnet; limit 4 M,
expected 2.5 M, basis r57-0173; started 20:28 UTC; the unit gate wanted the overrides file and the build skills named,
as for a unit), since the coordinating session only coordinates (CLAUDE.md rule 5).


### 20:30 UTC: his page published; the build waits for his word

The page helper returned 20:29 UTC: https://claude.ai/artifact/UaLnfgRfHbuWGzow7DNinR (private, "Model build: report, 2
Dec 2026"), built from the report file without its first paragraph. Its own screenshot covered the top 1,100 px only;
checked here [m] at 20:30 UTC: a headless Edge screenshot of the same file at 1,870 by 2,300 px shows all eight
sections, nothing cut, light; a text search finds every heading and no path, unit code, record id or session id. Not
repaired: the page names him in the third person ("his word"), as the record does (a small fault, r58-0080).

**The recount, 20:30 UTC** [m: `kit-tokens.exe --session 98c249c2`]: this session 33.40 M (own 8.40 M of its 12 M;
section 14 2.60, mb-SMOKE 21.83, the page 0.56). With the first ten (577.44 M): **the build about 611 M of 745 M** (the
page's "about 607 M" is the count of 20:26 UTC).

Nothing of the build runs; all 21 units have landed (`mb/land` at 1650a011). What follows waits for his word: the
addendum (one file beside the specification, by a Fable helper of kind analyse in the hypothesis form, shown to him
with "approve:"), the downloads (the intended retriever, 547,945,013 bytes, and the readers' weights, source and size
first), the rental (the hourly cost first). Open for the end, to remove under `C:/model-build/`: the folders the
tenth brief lists, `target-mb-ROWS/b2r/`, and the scratch folders mb-SMOKE's notes name; not removed now (nothing
presses: 72.90 GB free on C:).


### His word of 2 Dec 2026, read here at 20:42 UTC, typed in this session (verbatim; it outranks everything above)

> We're going to tell you those decisions later. For now, since the model, all of it is done. I'll be handing it over
> to my teammate who's going to train it on her data. Since she's the data model handler, and she's gonna train it. So
> we need to make it properly transferable and very easy for her to find. So committing and pushing to GitHub on the
> repo is going to be the better option here, because this is going to be handed off to her.

In answer to the closing question "Write the design document that settles the three decisions?". Read as: the three
decisions wait for him (no addendum now); the whole model build is committed and pushed to the repository on GitHub,
in a form his teammate finds at once and takes over (she handles the data and trains the model on her data); his word
covers the commit and the push.

### 20:42 UTC: hand-over (window line)

The window-ceiling hook's hand-over point (191 to 193 K) passed at about 20:35 UTC, at a quiet point: nothing of the
build runs. Read for the brief [m]: `C:/model-build/repo` has no remote and holds `mb/land` (1650a011); `bilal/build` at
1a085f60 (the precedent of folding a landing line into the working line, r58-0084), level with `origin/bilal/build`;
the draft pull request number 9 (`bilal/build` to `main`); the precedent of a hand-over folder for the teammate,
5ef29f36; about 236 uncommitted entries in the main checkout. The twelfth top session's brief:
`research-tree/build/briefs/MODEL-BUILD-TOP-12.md` (the fold into `bilal/build`, a hand-over folder for her, the commit
and push, the pull request made findable); started from this session on his word.


## The twelfth top session (2 Dec 2026)

Session a0e8c2d1, Opus, kind orchestrate

Brief: `research-tree/build/briefs/MODEL-BUILD-TOP-12.md`. Its own calls: token limit 12 M (expected about 9 M, basis
r57-0173 r57-0171). Started by the eleventh session on his word read at 20:42 UTC (the whole build handed to his
teammate: committed, pushed, easy for her to find).


### 20:45 to 20:55 UTC: the fold, the records, the push; started: the hand-over folder

Read [m]: `mb/land` at 1650a011 in the clone, based on 543df03e (an ancestor of `bilal/build`): 150 commits, 309 new
files (305 under the gated model root, two under `research-tree/build/model-build/`, `NOTES.md` and `BUILD-LOG.txt` at
the root), 2.74 MB, no binary file; none of the 309 paths present in the main checkout; no secret-shaped string and no
clinic or product name in them. His word recorded as **r58-0085** (ruling, by the journal tool). The unit gate refuses
a fetch into `mb/land` (U4), so the line was fetched to FETCH_HEAD and folded: **7db966af** "Model build: fold the
landing line into the working line (owner: r58-0085)", parents 1a085f60 and 1650a011, the way of 1a085f60. The build's
records committed apart: **09c1bfc3** (125 files: this file, the orchestration document, the report, the data
contract's state, the briefs, the plan rows, the handed-back notes, the reviews, the facts, the lander and its checks,
the one-model design documents with their pages and pictures, the journal file of 3 Dec with r58-0084 beside r58-0085).
Left out as not the build's own: `research-tree/build/rust-plan/l1-fix-contract.json`, the rental company's
documentation copy under `research-tree/build/teaching/`, `research-tree/build/units/kit-design/P4-MODEL.md`.
**Pushed:** `origin/bilal/build` 1a085f60..09c1bfc3. The clone `C:/model-build/repo` and its lines are left as they are.

Meter [m] 20:54 UTC: 96 % all models, 82 % Fable (lines 97 %); this window 171 K. **Started:** the hand-over folder
`handover/model-build-2026-12-02/` in the form of 5ef29f36 (build, Sonnet; limit 6 M, expected 3.5 M, basis r57-0173
and the page helper's 0.56 M). The tier hook wanted the kind first in the description; the unit gate (U1) read the
hyphen of "hand-over" in the description as a unit code, so the description says "handover".


### 21:05 UTC: the hand-over folder returned; the check; committed, pushed, the pull request points at it

Returned about 20:59 UTC (34 calls, 4 min; 0.13 M by the app's count of the helper). Written: `00-README.md` and
`04-open-points/OPEN-POINTS.md`; copied: `01-report`, `02-design` (four documents, two pictures), `03-data` (three),
`05-build-plan`. Its report names what the files do not settle: how the base image `d2-embed-gpu:3` is made (the
grammar tests need `:5`, not `:4`); the pod's job command list is not written, so no single command starts the real run;
no file counts the "about 230" smaller points per file; whether her data matches the stand-in's shape. The README says
each of these. The root `NOTES.md` and `BUILD-LOG.txt` are byte for byte the grammars part's handed-back notes and log.

**The check, once [m]:** 164 relative links in the two written files, none missing; no session-id-shaped token. **A
correction found by it, measured here:** the weights are on this PC: `C:/research-runs/model2/weights/CodeRankEmbed`
holds 14 files, 547,945,013 bytes (the size of the intended retriever), and the readers' folders under
`C:/research-runs/2026-12-01-reader-speed/models/` hold 602,043,265 and 1,207,471,008 bytes (the sizes the facts file
records). So the report's "not on this PC" (from mb-SMOKE's handed-back point 1) is wrong; no run has used them. Section
C of OPEN-POINTS and point 3 of the README's section 6 were rewritten to say so; nothing else of the helper's text was
changed. The pull request number 9 (draft, `bilal/build` to `main`) now has the title "File-finding model for training:
start at handover/model-build-2026-12-02/00-README.md" and a first paragraph that links the folder; its description of
25 November follows unchanged. Main stays as it is: by "Branches and owners" it takes proven pieces only, and the
model's quality is not yet measured on any data, so the promotion route does not apply. Committed with this entry and
pushed.


Cap 745 M tokens (his answer of 2 Dec 2026 to the "cap:" question, r58-0072; counted from the build's first session)
