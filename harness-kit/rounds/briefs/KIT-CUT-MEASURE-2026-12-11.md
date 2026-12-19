# How real large jobs cut under a real plan: the brief (11 December 2026, reworked the same day)

Written by the kit's coordinating session (the positions session; Claude Code session b06c3d2b now; Fable) on the
owner's word. One orchestrating session works from this file. The owner's words in section 1 outrank the rest.

**Reworked on the evening of 11 December 2026 (after 16:00 UTC), on his "Yes, rework it", before any start.** Against
the first version: the pass line is computed and fixed before any plan is made (section 2); three plans a job, not
one (section 4); the jobs are the three long stretches, with the reason the single-task jobs are left out (section
3); a count of what a plan recalls from memory (section 4); what this run cannot show is part of its result (section
5); the cap is computed again (section 6); the steps that come after are named, none of them part of this run
(section 7). The pipeline it follows is the corrected one: D260 to D271 read together with D272 to D283.

## 1. His words (verbatim, 11 December 2026)

He was told, with the final pipeline's page: "What decides it. Whether real large jobs cut into many pieces. Our two
ways of counting disagree: one puts the largest tied piece at about an eighth of the job, the other at about two
thirds. That can be measured without building anything." Asked "Prepare the measurement of how real large jobs
cut?", he answered:

> Yes, prepare it

His ruling of the same day on time, which governs how jobs are chosen and how results are said:

> Hey, also, I just noticed that we are mentioning again and again that 5 hour tasks that we are not no speed up in 5 hour, speed up above 1 hour, etc. etc. Then I'm assuming that the formula we're making has the variable of time in it as well, because we're using time to measure whether how much speed up is going to come. If that is not, if the formula does not have the variable of time in it, by my current understanding of how you're understanding it, you're probably doing it wrong. And I also like to mention that the variable of time being in the formula would be incorrect, because it does not, because the nature, because the reason of whether speed up happens or not cannot depend on time itself. Because if we have a process that will take 1 hour and it is extremely serial, no possible way to speed it up, hypothetically speaking, the time does not matter here, we would get no speed up. So that's what I'm getting at with, I think you're relating two concepts. You're building a relation between two things that in actuality do not have any relation. So that might be one of the reasons why we're not able to achieve our goals and keep getting misdirected.

His ruling after the first test by hand is in `research-tree/build/KIT-POSITIONS-STATE.md` (the section of about
13:20 UTC), in full. From it: "this was disappointing that you tested it again on a 5 minute job, even though I told
you that the like very small jobs don't matter"; "splitting the code into independent pieces is not a problem
anymore ... The surrounding infrastructure of that work is what is our problem".

Later the same day, when the box asked him to start this measurement by its name alone:

> This what you're asking me to start, I'm confused. What is the next step that you're asking me to start? Like you're being vague again.

Then, after it was explained:

> I need to like think and reason on whether this is the best approach of testing and evaluating the formula itself, etc., and whether these two open source repos are a good choice for this, and whether the way of approaching this testing, method of doing this would be good or not. So what do you think about this?

He was given the assessment that is in `research-tree/build/KIT-POSITIONS-STATE.md` (the section "his questions on
the next step, the formula, and whether the test is the right one"). Asked "Rework the test plan this way before
anything starts?", he answered:

> Yes, rework it

Read as [mine]: the split by positions is the given and is not what is tested. This run measures one input the
formula cannot take from a count: what a real plan gives on real large jobs. It does not test the formula, and its
result says so. Jobs are chosen by how they are built, not by hours. Nothing is sized down to fit the cap. Anything
said to him names what was done in plain words, never by a label of ours.

## 2. What is measured, what is not, and the pass line

- The final pipeline and its formula: `docs/program/hypotheses/KIT-FINAL-PIPELINE-AND-FORMULA-HYPOTHESIS-2026-12-11.md`
  (D260 to D271), read together with the same pipeline with the earlier work carried into it:
  `docs/program/hypotheses/KIT-FINAL-PIPELINE-CARRIED-HYPOTHESIS-2026-12-11.md` (D272 to D283; its D274 is the cut and
  what it reports, its D276 the kinds of plan entry). Both on paper; neither passed by him. The formula's program
  is the carried copy `C:/Users/User/Documents/projects/kit-sandbox/scripts/v2/formula/final/carried/model.mjs` (the
  final pipeline's with three switches; with them off it gives the old figures exactly); its tables
  `kit-sandbox/runs2/formula/final/carried/CARRIED.md`; the count of rings and chains on the 57 recorded large jobs
  `kit-sandbox/scripts/v2/formula/final/carried/chains.mjs`, output `runs2/formula/final/carried/CHAINS.md`. Facts:
  `research-tree/build/KIT-CURRENT-FACTS.md` (sections 4b and 4c).
- **This run measures an input. It does not test the formula.** The formula describes a pipeline that is not built:
  in the words of the notes on performance models (`docs/program/learning/MECHANISMS-PERFORMANCE-MODELS.md` 7.2, 7.5)
  it is a projection, and it earns trust only when the changed system is measured, its outputs set against the
  model's and its measured inputs against the inputs assumed. The workload is the weakest input; this run measures
  one half of it.
- Two inputs about the work decide whether a job pays: how it cuts, and what a place costs the plain session (his
  words: "how a job cuts and what a piece costs"). This run measures the first. The second needs plain sessions
  timed on the same jobs (section 7); it is not measured here, and no verdict of this run goes beyond "out" or
  "open at this pace".
- What goes through one hand, since the carry-over (D274, from the recheck's D166): only a ring. A connected piece
  whose reads all go one way is a chain of steps, not one hand's work; the bound is the heaviest chain, a ring
  counted whole. On the 57 recorded large jobs [counted]: with outlines trusted the largest piece is one single
  large function in 46 of 57 (rings in 8 of 57), so the two figures are one; read cautiously the largest piece is
  64 % of the lines, its largest ring 52 %, the heaviest chain 58 %, which is now the cautious input.
- **The pass line, computed before any plan** [computed; estimates]:
  `C:/Users/User/Documents/projects/kit-sandbox/runs2/formula/final/cut/PASSLINE.md`, by
  `kit-sandbox/scripts/v2/formula/final/cut/passline.mjs` from the carried program (16 lanes, 4 slots, checkpoints
  on, the suite in parts off, each codebase's whole check at its measured seconds: Hono 275, Black 424, Vue core
  1,256). "Pays" is the gate of the formula paper's plan (`research-tree/build/FORMULA-PAPER-PLAN.md`, 2d): the gate
  leaves the plain session and the median speed-up over 600 draws is at least 1.5. In short:

  | job | pays with this share of the work through one hand, if the plain session needs at least | never pays from |
  |---|---|---|
  | `hono-w1-3` | up to 20 %: about 3 s a place (35 minutes); 31 %: 4 to 5 s (46 to 56 minutes); 45 %: 10 to 14 s | 58 % |
  | `black-w2-4` | up to 20 %: about 4 s a place (41 minutes); 31 %: 5 s (51 minutes); 45 %: 14 s | 58 % |
  | `core-w2-4` | up to 12 %: 5 to 7 s a place (56 to 77 minutes); 20 %: 7 s; 31 %: 10 s | 45 % |

  Plain-session paces measured so far run from 0.63 to 10 s a place by kind of job; none is measured on these jobs.
  Do not change the program or its output. Run it once more before the method is sealed and say so if a figure
  differs.
- The count has two readings (`research-tree/build/units/kit-fields/PIECES-COUNT.md`): trusting outlines, the
  largest piece is a median 12 % of a large job; read cautiously, 64 %. Its own limits: links the recorder could not
  resolve are absent, and "whether a head could write the outlines that cross them (D243 seams) was not tested".
- The designs name this measurement: D249 row 2 of `KIT-ARCHITECTURE-FLAWS-HYPOTHESIS-2026-12-11.md` ("which reading
  a head's seams make true"); D261 of the final design ("count first: on real plans of large jobs, the largest
  connected piece and the longest chain"; refuted if "real plans show the cautious reading"); D263 (refuted if
  plans "need amendments on more than about 2 % of places"); D271, third item; and of the carried pipeline D274
  ("count first: on real plans of two hour-long jobs, the ring share and the heaviest chain; the doubts that
  bridge"; refuted if "real plans show rings holding more than a third of the work on most large jobs") and D276
  ("count first: on the counted large jobs, the share of places that are instances of one rewrite").
- Already run: D249 row 2 on four pull requests, with a unit floor of 45 places
  (`research-tree/build/units/kit-fields/UNITS-TEST.md`, section 2: one head a job, blind to the authors' change,
  0.09 to 1.46 M tokens, 29 to 360 s). Its runner and settings are in
  `C:/Users/User/Documents/projects/research-runs/kit-units-test-2026-12-11/` (`tools/run-session.mjs`,
  `tools/session-settings.json`, `tools/tokens.mjs`, the heads' logs and prompts): use them, so that these heads
  are like those.

The question: on real large jobs, when a real head fixes first what crosses pieces, how much of the work is still
tied into one piece, how much of that piece is a ring (which needs one hand) and how much is steps in an order,
how heavy is the heaviest chain, how many pieces and groups are there, how many doubtful links bridge two pieces,
how far do three plans of one job differ, and what does the plan cost at this size.

## 3. The jobs

Three long stretches of development from the first packet, `research-tree/build/units/formula-paper/c2-packet/jobs/`
(each with `JOB.md`, `REQUEST.md` word for word, `prepare.sh`, `given.txt`); codebases on this PC under
`C:/Users/User/Documents/projects/kit-sandbox-codebases/`; nothing to download.

| job | what it is | places outside tests | request | the count's largest piece, trusting / cautious (its windows, all places, by lines) |
|---|---|---|---|---|
| `hono-w1-3` | Hono from its 94th commit to version 1.x, 266 commits | 646 | 19.8 KB, 29 given test files | 3 %, 36 %, 31 % / 68 %, 75 %, 85 % |
| `core-w2-4` | the first weeks of Vue 3, 171 commits | 637 | 7.7 KB, 16 given test files | 10 %, 31 %, 12 % / 87 %, 83 %, 70 % |
| `black-w2-4` | Black from its first commit to May 2019, 516 commits | 573 | 41.9 KB, 51 given test files | 17 %, 16 %, 39 % / 65 %, 72 %, 78 % |

Why these [mine]: they are the largest jobs that have a request; three codebases; the count's two readings lie on
both sides of the pass line on every one, so the outcome is not known in advance.

What they are, to be said in the result as it stands here: each is a stretch of 171 to 516 commits handed over as
one request made of the authors' commit messages, with the tests given. That is a backlog of many changes, the kind
of job that cuts most easily, not one long task. The three codebases are well known, so the models have very likely
seen their finished code. Two languages. A sample of convenience (the notes, 8.7): a bad result here decides; a
good one says only that the split does not rule the pipeline out on jobs of this kind.

Not run, with the reason:
- `hono-w5`: a fourth stretch, the second from one project; it adds least.
- The packet's four single pull requests (`core-pr09`, `black-pr11`, `black-pr01`, `hono-pr02`): they are
  mechanical changes (a type annotation on every export; one file split into modules; seven adapters moved into
  packages) or one small connected change with a data table. By `PASSLINE.md` a job like `hono-pr02` or `core-pr09`
  pays at no split unless a plain session needs 4 to 7 s a place or more, and `hono-pr02` was timed at 0.63 s a
  place (268 s in all). Their split changes nothing that is done next.
- So the set holds no single long task that needs thought. None exists on this PC for these codebases. Say so.

## 4. What you do

**Stage 0. The method, written and sealed before any head runs** (`research-tree/build/units/kit-cut/METHOD.md`): what
exactly is counted and how, derived from the designs named in section 2 and from the positions rule (D157 and D161
of `docs/program/hypotheses/KIT-POSITIONS-HYPOTHESIS-2026-12-10.md`, notes
`docs/program/learning/MECHANISMS-CODE-POSITIONS.md`); the alternatives you weighed; the pass line as it stands in
`PASSLINE.md`. When it is finished, write its SHA-256 into the state file; no head starts before that line is
there, and the method is not changed after it (a fault found later is written beside it, not into it). It must
meet these, each from the record:
1. The head does the final pipeline's stages 1 and 2 by hand (its section 6, with what the carried pipeline's
   section 6 puts under those two stages): from the request and the base copy only, blind to the authors' change,
   it names the places, says for each what it leans on (another place's outline or its inside) and in which
   direction, and writes the entries that cross pieces in the kinds of D276 (outline, shape, reserved name, a list
   declared as a reduction, a convention with its check, an order, a forwarding form, a rewrite written once for
   many sites). Its output is a file in a fixed form that a program can count. The cut itself is computed by a
   program from that file, as D261 says.
2. For each plan, by program: the places; the pieces; the largest connected piece's share (by places, and by lines
   where lines can be had); inside it the largest ring's share and the heaviest chain with a ring counted whole;
   the longest chain; the largest set of places none of which waits for another; the groups of the smallest size
   D262 allows and whether the graph of groups has an order (D274); the share of places that are sites of one
   rewrite (D276). `chains.mjs` holds the count's own way of finding rings and the heaviest chain: use its
   definitions, so that a plan's figures and the count's are like with like.
3. The same job in the authors' recorded change, by the count's own programs on the whole range (both readings;
   `kit-sandbox/scripts/v2/formula/fields/PIECES/pieces.mjs`), and the plan set against it: how much of the authors'
   change the plan names, and how many links of the authors' final code run between places the plan holds apart
   with no entry for what crosses. Those links counted as ties give the upper figure for that plan. The authors'
   change is one solution: a place the plan names differently is not a miss; say how places are matched and give
   the share left unmatched.
4. The plan's cost at this size: the head's seconds, tries, tokens, entries; set beside the formula's assumed
   growth of the seams with the places (inputs `H350` and its exponent).
5. The two readings also differ on doubtful links (unresolved calls, state reads, the reach of tests), which no plan
   settles. Say for each job how much of the gap they are and what evidence exists (the traced call pairs for Black;
   0 misfits in 1,005 accepted places on the old kit; the join of the test by hand). Judge a sample of such links
   from the authors' final code only if the plan's two figures lie on both sides of the pass line.
6. What a plan recalls from memory, by program: the names of files, functions, types and methods a plan introduces
   that match the authors' final code and appear nowhere in what the head was given (the request, the given tests,
   the base tree). Count them, list them, and give their share of all the names the plan introduces. This is a
   description, not a verdict: conventional names coincide, and the list lets a reader judge.
7. Three plans a job, and the verdict. Each plan gives a lower figure (its own ties, point 2) and an upper figure
   (point 3). For each job give the middle and the range of each over its three plans. Then, against `PASSLINE.md`:
   the job is **out** if even at its middle lower figure it would need a pace above 10 s a place (the highest
   measured) under every kind's inputs; otherwise it is **open**, and the result gives the least pace it needs at
   the middle lower figure and at the middle upper figure. The run's own sentence is one of two and nothing
   stronger: "the split rules the pipeline out on these jobs" if all three are out; "the split does not rule the
   pipeline out on jobs of this kind" if at least two are open. Three is the least number of plans that gives a
   middle and a spread [mine]; say that it is three.

**Stage 1. The heads.** Three plain sessions a job, nine in all: each fresh, each independent (no head sees another
head's plan, log or folder), model and effort and settings as the heads of the test by hand, each in its own copy
under `C:/Users/User/Documents/projects/research-runs/kit-cut-2026-12-11/` made by the job's `prepare.sh`; run one
at a time on a quiet machine, timed, in the background, without polling. Order: one head of each job first; then
stage 2's counts on those three, as the check that the programs work on real plans; then the other six.

**Stage 2. The counts** of points 2 to 7, by programs under `kit-sandbox/scripts/v2/formula/final/cut/`, outputs
under `kit-sandbox/runs2/formula/final/cut/` (`passline.mjs` and `PASSLINE.md` are there already and stay as they
are).

**Stage 3. Into the formula, unchanged.** Each plan's measured structure (`g`, `dq`, places, its codebase's whole
check) put into the carried copy of `model.mjs` as it stands: what it computes for that job, gate in, for each
kind of job, with the lower and the upper figure. Its three switches (the head of the file names them): `ck` on
(checkpoints); `parts` on only for a codebase whose own runner runs its suite one file after another (say for each
codebase which it is); `pat` at zero, and once more at the share of rewrite sites the job's plan gives (point 2).
For `g` give both: the heaviest chain with a ring counted whole (the carried pipeline's input) and the largest
connected piece (the final pipeline's), so that the two can be told apart on real plans. No new formula, no new
curve.

Keep every plan's file as the head wrote it, with its groups and the entries that cross them: the second step of
section 7 uses a plan as it stands.

Not done here: no code is written for any job, no unit, no pipeline run, no plain session timed, no test run.

## 5. The result

`research-tree/build/units/kit-cut/CUT.md`, last line `DONE`: for each job its three plans' figures with their
middle and range, the upper figures, the count's two readings beside them, the plans' cost, what was recalled from
memory, what the formula computes with them, and the verdict of point 7 with the pace the job needs. Then plainly:
what holds; what this is (three stretches of development, three plans each, three well-known codebases in two
languages, early history); and what it does not show: it does not test the formula; it does not measure the plain
session's pace, without which no job is known to pay; it holds no single long task that needs thought; a plan's
ties are what a head says and what the authors' code shows, not what pieces written apart would do. Every figure
with how it is known. One page for the owner, published privately: for each job one picture of the job as its
pieces under its three plans, the largest marked, beside the two counted readings and the pass line; little on the
first screen; looked at once as rendered (project memory "Local page build and preview"). A hand-over note in the
shared notes folder.

State file `research-tree/build/KIT-CUT-STATE.md`, first lines `Session <first 8 characters of your session id>`
and `Cap 78 M tokens`; kept current after every stage; files written early.

## 6. Limits

- Kind orchestrate, model Opus, effort high. Helpers by the tier routes (`.claude/hooks/tier-routes.json`), each
  with its limit line and no helpers of its own; read `harness-kit/ORCHESTRATION.md` before the first helper.
  `token limit 78 M (expected about 62 M: your own window 22 M, nine heads 36 M, helpers 4 M; basis: heads measured
  at 0.94 to 1.46 M for 219 to 465 places in the test by hand, taken at about three times that for these requests
  and plans, so about 4 M a head; that test's coordinator 30.7 M and the final pipeline session 10.4 M for a
  session's own window, with nine heads to watch; the cap is the expected sum times 1.25, as in the first version)`.
  The cap holds everything: you, your helpers, every head. Count from the transcripts after every stage (input,
  cache writes, cache reads, output, once a message id). At the cap: stop, write what is done, ask with "cap:".
- Your own window is the largest single cost: read the files named here and no others unless the method needs them;
  keep programs' output in files; no waiting loops.
- The meter, read on the evening of 11 December when the card was put: weekly all models 67 %, weekly Fable 81 %,
  reset 17 December 06:00 UTC.
  Read it again before the heads start. Nothing of this run goes on Fable.
- The measurement on the owner's account of how many requests are served at once is finished
  (`research-tree/build/units/kit-fields/MEASURED-HERE.md` ends DONE): there is nothing to wait for. Other sessions
  of his other projects may be running: time a head only while your own work is quiet, and say what else ran.
- No install, no download, no training. No project name, path, identifier or code goes into a web search or an
  outside request. The teammate's branches and files are read only.
- You share the checkout: touch only your own files; commit nothing; never stash, reset or switch branches. The
  facts file is the coordinating session's. Shell calls under 240 s; close what you start.
- Design questions are not put to the owner. Where the designs do not say how a stage is done by hand, do it the
  plainest way that keeps to their decisions, and write down what you chose and why.
- Your last message is for the owner: at most six short lines in plain words, at most three numbers, each thing
  named by what it is and never by a label of ours: for each job whether its split rules the pipeline out or leaves
  it open; how far three plans of one job differed; what a plan cost at this size; what is still not known. Then
  the page's link. No file paths, no record ids.

## 7. What comes after (not part of this run; each needs his own word)

1. Plain sessions timed on the jobs this run leaves open, with the predictions sealed first (the packet's
   `PROTOCOL.md`, `LOGGING.md` and `PREDICTIONS.md` are prepared; they were written for another machine). It needs
   the jobs' test dependencies at their old commits, which is a download to be named with source and size. It gives
   the pace, the baseline of every later claim, and the first check of any part of the formula on a long job.
2. With the split and the pace of a job both measured, the formula's figure for that job is sealed. Then the route
   the gate takes on large jobs, sessions on groups with the first kit's landing program, by hand on one job that
   is open and one that is out, against the sealed figures.
3. Only then a build, and the test sized for a paper: about twenty long jobs, three runs a side, several codebases;
   jobs that are single long tasks, in code the models cannot know, in more languages, one of them a job that
   should not speed up.
