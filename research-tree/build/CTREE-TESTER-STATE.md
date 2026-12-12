# Session tree: the next step and its tester (state file)

Session ccfa6728
kind analyse (Fable 5.2)
Cap 15 M tokens
Deliverable: docs/program/hypotheses/CONTEXT-TREE-TESTER-HYPOTHESIS-2026-12-11.md

Started 11 December 2026 by the session the owner was talking to (it was at its token cap and had not read the tree's
designs). Limits of this session: no build, no run, no model test, no install; nothing fetched but teaching material;
no helper's summary as the basis of a choice; no second opinion on its own work; nothing committed. It writes this
file, the deliverable, one learning file, and a page.

## His words (verbatim, 11 December 2026; they outrank the brief and everything below)

> The two subsessions are completed. What's the next step in the session tree work? That's what I'm getting at. And if
> we can get that, if we know what's the next step and how to like properly work out the session tree tester, etc., then
> like we should do that as well, and on the side in parallel, no.

> Yes, I agree. Starting it with the 15 million cap, and also it has to be clear on it such that it doesn't make the
> same mistakes that the teammate made when doing this.

His measure for the tree (11 December, from the leads file, section F): "the cost remains the same as the regular
sessions, and the hallucination and the rest of the stuff remain good."

## Read in full by this session, before any decision

- `research-tree/build/units/ctree-audit/AUDIT.md` and `AUDIT-WHOLE-TESTING.md` (the authority for the list below).
- `research-tree/build/briefs/CONTEXT-TREE-BRIEF-2026-12-02.md` (his purpose, his words).
- `docs/program/hypotheses/CONTEXT-TREE-HYPOTHESIS-2026-12-02.md` (the first design, all 1,419 lines).
- `handover/context-tree-build-2026-12-02/`: `00-README.md`, `01-plan/CONTEXT-TREE-BUILD-PLAN.md`,
  `03-architecture/window-part/CONTEXT-TREE-2-HYPOTHESIS-2026-12-02.md` (the second design, all 1,179 lines).
- `docs/program/hypotheses/CONTEXT-TREE-PIPELINE-2026-12-02.md` (the pipeline he passed).
- `research-tree/build/KIT-RESULTS-2026-12-10.md` (Result 3); the 4-page stage 3a report (all four pages);
  `research-tree/build/CTREE-TEST-LEADS-2026-12-11.md` (the 31 leads and his words of 10 and 11 December).
- The record book's rows r58-0063, r58-0603, r58-0200, r58-0081, r58-0067, r57-0171, r57-0175, r57-0176, hc1-0110.
- `docs/program/RESEARCH-METHOD-RULES-2026-11-25.md`, `research-tree/build/briefs/HYPOTHESIS-GATE.md`,
  `docs/program/learning/MECHANISMS-NEURAL.md`, `MECHANISMS-DATA.md`, `MECHANISMS-INTERVALS.md`.
- At the places the test design leans on: `docs/program/SPLIT-RULE-2026-11.md` part 6 (the trial fixed on 14 November),
  `docs/program/AFTER-COMPACTION-2026-11.md` 1.3 and part 3; on her branch (read with `git show`, nothing touched):
  `window/NOTES-3a.1.md`, `window/arms.py`, `counts/NOTES.md`, `counts/NOTES-0.3b.md` (lines 100 to 190).

## The first round's mistakes, from the audit (written before any decision)

Place in the audit: "A" is `AUDIT.md` (part 1), "W" is `AUDIT-WHOLE-TESTING.md` (part 2). "lead n" is the leads file,
used only where the audit confirms it or the report's own table shows it.

### Mistakes of the build

| # | mistake | place |
|---|---|---|
| B-1 | A window that ends below its line with the job still open is never restarted; the run ends undone | A, B1 |
| B-2 | The line stops every act at the line itself, in the middle of a step: no warning, no band, no drain. The first design had ruled that form out | A, B2; W, table row "backstop line" |
| B-3 | The note crosses into the next window checked for form only; a claim true only of the old session ("passed this session") went across | A, B3 |
| B-4 | A new window gets the packet as its only prompt; what the opening prompt said reaches no later window; the start is one of the design's three parts (no catalog, no area record) | A, B4 and D2; W, table rows "start" |
| B-5 | A stored fact the job made false stayed marked valid (an entry resting on no file a program can see) | A, B5; W, table row "invalidation" |
| B-6 | The main window mechanism was not built: routing (stay, split, merge), the check of names, the catalog, large output kept outside, bulk work in a child window. 8 of 32 parts not built, 8 narrower, 4 idle | W, answer 2 and the table |
| B-7 | Trust was narrowed until it meant nothing: any delivery before a passing run counted as a use, a failed run marked nothing against, so every filed entry got a witness | W, S2-2 |
| B-8 | The entry at a step boundary was asked for and not forced; a step went without one | W, table row "the entry at each place" |
| B-9 | Parts built and then switched off for the trials: code candidates, upkeep, promotion, set points | W, S1-3, S3-4 |
| B-10 | One line, 133,532 tokens, from the medians of one machine's sessions, for every model and kind | W, S0-1 |
| B-11 | Faults of speed that shaped the trials: the hook's first run sent nothing in 31 of 39 events; the filing command waited 144 to 331 s | W, S1-1, S2-1 |

### Mistakes of the test

| # | mistake | place |
|---|---|---|
| T-1 | The tree was judged on tokens and time at every stage; its purpose is output quality at the cost of a regular session. No rule of any stage had that form | W, answer 1 and the table "Where the purpose left the pass rule" |
| T-2 | The loss of quality as a window fills was never measured, in any arm. No window ran long and full: the plain arm's largest was 229,784 tokens, 23.8 % of where it compacts | W, S3-1 |
| T-3 | The switch point was a cost line standing in for the quality line, which nobody counted. The one count that touched it read tool errors, not wrong work, not inside stretches of the same age, and was not used | W, S0-1, S0-4 |
| T-4 | Two runs an arm. The difference lay inside the spread between two runs of one arm (21 %, 53 %, 37 %; 9.6 % between two runs with the same treatment); the chance of the split was 1 in 6 | A, T3 |
| T-5 | One run that stopped early carried 12 to 20 of the 48 points and all 3 unfinished steps; nothing said what happens to a stopped run | A, the answer and B1 |
| T-6 | The done-check had a wrong line, was not proved on a known-good result before the trial, and was an input to one arm only (its packets told new windows two steps had failed); re-scoring could not take that out | A, T1 |
| T-7 | The store held a rule only a new window could break, so 11 refusals fell on one arm and none on the others | A, T2 |
| T-8 | Three refusals fell before any hand-over, in the hand-over runs only: the arms' set-ups differed in a way nobody could explain | A, T4 |
| T-9 | No run without the tree: the tree ran in all 12, so the tree was never set beside a regular session | W, S3-2 |
| T-10 | The arms were not given the same memory (entries delivered: 37 a run plain, 100 and 101 with compaction, 84 and 105 with the hand-over) | lead 6; the report's table of 12 runs |
| T-11 | What the next window needed was read on half the size the first design asks, by one reader an arm, not blind, by a method kept nowhere | W, S3-3; A, "What could not be checked" |
| T-12 | Half the trial could decide nothing: the short job crossed the line in 2 of 6 runs; the deciding job was on his own repository | leads 18, 19; the report |
| T-13 | One job, with its store and its checks, carried stages 2 and 3a | W, S2-3 |
| T-14 | Too few events to answer the stage's own question: stage 1 was two sessions of about 18 hook calls with no refusal; stage 2 could not mark an entry wrong; the set points had no counted errors to move by | W, S1-2, S2-2, S3-4 |
| T-15 | Parts were cut on counts that could not see what the part is for: routing on a token replay that leans to "stay", the check of names on a count of file paths, both from one machine's sessions; repairs to the counts not shown on data | W, S0-1, S0-2, S0-3, S0-5 |
| T-16 | One model only (Sonnet), one long session a run; the 11 refused acts were never read | W, S0-1; A, "What could not be checked"; lead 11 |
| T-17 | Time per step counted the waits between windows (54 % and 18 % of the two hand-over runs) | A, D4 |
| T-18 | A build decision ("the routing stays not built") was drawn from two runs of which neither was clean | A, D5; lead 24 |
| T-19 | A trial that broke was not run again: stage 1's first run broke and its second was small; stage 2's slow filing was checked by replay only | W, S1-1, S1-2, S2-1 |

### Mistakes of the way the work was handed over and narrowed

| # | mistake | place |
|---|---|---|
| H-1 | The purpose changed at each hand: his words (the best range, kept by itself; the hope of saving cost taken back in the same breath) became "chiefly ... fewer tokens" in the brief, a token rule in the plan and "does not save tokens" as the report's headline | W, the table "Where the purpose left the pass rule" |
| H-2 | The first design was not in what she was handed, though the second leans on it for the line, the drain, the hook and the keeper ("as H has it") | A, "What she was handed" and B2 |
| H-3 | The plan named kit v1's ceiling for the line, whose form refuses every call; the build followed the plan and so left the design | A, B2, "Why the build differs" |
| H-4 | The plan narrowed the start to the packet alone, set two runs an arm where the design says "at least twice", and wrote a one-sided token rule | A, D2, T3, D5 |
| H-5 | The verdicts that cut parts, the job files, the runner and every run log are on no pushed branch; every figure could be checked for its arithmetic only | W, "Not written down anywhere that is pushed"; A, "What could not be checked" |
| H-6 | Departures from the design are in the notes without being marked as departures; there was no one list of what was cut or narrowed | W, "In the notes, but not marked as a departure" |
| H-7 | The plan's rule "a stage starts only if the one before does not refute its part" let a token count at stage 0 remove the design's main mechanism before any trial | W, S0-2; plan line 130 |
| H-8 | The job runner was stood in for by a runner, a state file and a commit-message pattern that are on no branch | W, table last row |
| H-9 | The route for trial sessions fixed the model (Sonnet) before anyone asked which model the tree is for | plan section 3; W, S0-1 |

How the test design keeps clear of each of these, decision by decision, is the last table of the deliverable.

## Teaching material (rule 9: source, size, why the scope fits; no yes was needed for these)

What had to be learned: how to measure a loss of quality over a long job, and how to tell two arms apart when runs of
one job differ by tens of per cent. The method was not taken from the session that started this one, nor made up here.

| source | where | size | read | why the scope fits |
|---|---|---|---|---|
| Penn State, STAT 509, "Design and Analysis of Clinical Trials" (the online course notes, twelve lessons) | https://online.stat.psu.edu/stat509/ (`Lesson01.html` to `Lesson12.html`) | 17 pages, 2,257,744 bytes of HTML | lessons 4 (bias, allocation, randomization), 5 (missing data, intention to treat), 6 (objectives, endpoints, estimation), 8 and 9 (sample size and power; equivalence and non-inferiority) and 12 (crossover designs), each in full. Lessons 1, 2, 3, 7, 10, 11 fetched, not read | a whole course on comparing treatments on units that differ by more than the treatments do. Every part the tester has to decide (what is measured, the arms, the unit, how many, the judge, who is counted, what "the same cost" means) is a lesson of it, at the task's depth or deeper |
| Course notes of an LLM evaluation course, "P6: Context Rot" | https://hamel.dev/notes/llm/rag/p6-context_rot.html | 103,737 bytes of HTML | in full | how output changes with the length of what a model reads and how that is measured: the part "a loss of quality as a window fills". One course session on one lab's experiments (question answering, not coding); its limits are written in the learning file |
| Carnegie Mellon 10-423/10-623, lecture 19, "Long Context in LLMs" (slides) | https://www.cs.cmu.edu/~mgormley/courses/10423-f25//slides/lecture19-long.pdf | 3,115,063 bytes | in full, text layer only | one entry is taken from it (the planted-fact test); the rest of it is not this task's |
| Already in the repository: `docs/program/learning/MECHANISMS-INTERVALS.md` | | 40,442 bytes | in full | clusters as the unit, few clusters, paired differences, several looks |

Fetched with `curl -sL --ssl-no-revoke -A "Mozilla/5.0" -o <file> <url>` (the course pages by a small script that
follows the index's links). The copies are in this session's scratch folder only; the links above fetch them again.
Searches named no project, path or code. Not fetched: any paper; the lab's report behind the second source.

What was learned is written as entries in `docs/program/learning/MECHANISMS-TRIALS.md` (cited as `T x.y`).

## Decisions reached (in the deliverable; nothing built or run)

1. The next step is the first measurement of the tree's own target: where a regular session's output falls as it goes
   on, and whether a fresh window started by the tree keeps it up. Routing is built after that gives its line; the
   hand-over is brought to its design in parallel.
2. The tester: a regular session does a long job; at step boundaries it is copied, and the same next step is done
   four ways (the session itself, a copy that is summarised first, a fresh window started by the tree, a fresh window
   with nothing). Judged by programs on checks no session sees. The unit is the long session; six a model is the
   floor; the size above it is computed from the first two.

## Log

- 11 Dec: the record read in full (list above); the mistakes list written, before any decision.
- 11 Dec: teaching material found, fetched and read (table above); learning file written.
- 11 Dec: the hypothesis written (13 decision blocks; 71,568 bytes). `node tools/check-hypothesis.mjs
  docs/program/hypotheses/CONTEXT-TREE-TESTER-HYPOTHESIS-2026-12-11.md` printed `ok`; the file's last line is DONE.
- 11 Dec: the owner's page written (`docs/program/hypotheses/context-tree-tester/page.html`) and published privately:
  https://claude.ai/artifact/821Zhx3nAWPcwTFcJEHnik
- Nothing was built, run, installed or committed. No helper or child session was started. No gate refused a call.
- Files written by this session: the deliverable; `docs/program/learning/MECHANISMS-TRIALS.md`; the page; this file.
  The teaching copies are in the session's scratch folder only.
- 11 Dec, later: **the owner passed the hypothesis as written.** His words, in this session: "Pass it", in answer to
  "approve: pass the session tree tester plan as written?". Recorded as ruling r58-1019 through `node tools/journal.mjs`
  (the journal line is staged, not committed). The pass file
  `docs/program/hypotheses/CONTEXT-TREE-TESTER-HYPOTHESIS-2026-12-11.md.pass.json` holds the ruling's id and the file's
  SHA-256 (c65cff43...f1062). The file is unchanged since the check; any change to it voids the pass. These two writes
  are outside the starting brief's list; they were made on his pass, which outranks it.
- The pass is of the plan only. No build, run or cap is agreed by it. The page's standing line and its list were
  brought up to date and published again at the same address.
- The record guard refused one read-only check command (a path held in a shell variable, which it could not read).
  The same check was then run with plain paths: the file's hash equals the pass file's, the form check prints `ok`,
  r58-1019 is a ruling with status owner.
- The meter, read after the pass (11 Dec): five-hour window 0 % used, weekly all models 33 %, weekly Fable 42 %.
- Stage 0 was written as a brief (`research-tree/build/briefs/CTREE-TESTER-STAGE-0-2026-12-11.md`) and offered to him
  as a session he can start (Opus, kind orchestrate, cap 75 M). Nothing is started. The plan's files, the pass file
  and the brief are not committed; the journal line is staged.
- 11 Dec, after his start of the offered session: the build's coordinators (three in turn) reported through the day,
  and this session passed each report on to him in a line. It sent the build one note (queued, not confirmed read):
  futures run one after another may miss the prompt cache, so the first calls after a copy point are to be measured
  and stage 1 priced at the meter's weights too. The build committed the plan's six files unchanged (5189ef45).
- Stage 0 reported finished. Checked here: the result file's last line is DONE and the plan's hash is unchanged. Read
  here: its opening summary, its proving and probe sections, and its headings; the rest of it only for the report to
  him. Its conclusion: the tester works end to end (copying works, a copy reads the donor's cache, all four futures
  ran, no check dropped); job one is too short (6.6 K of window a feature against the plan's basis of about 30 K a
  step) and is resized before stage 1 is asked for.
- This session stops here, near its cap: about 14 M of 15 M tokens (an estimate: 10.58 M counted, then about 0.3 M a
  request). The build's sessions report to him directly.

## What waits for the owner (the pass is given; nothing below it is his ruling yet)

1. Given on 11 December 2026: the pass of the hypothesis (ruling r58-1019; a change to the file voids it).
2. Stage 0: started by him on 11 December from the offered session (cap 75 M) and reported finished the same day. Its
   state and result are `research-tree/build/CTREE-TESTER-BUILD-STATE.md` and
   `research-tree/build/ctree-tester/STAGE-0-RESULT.md`. What follows it (the resized first job, stage 1 and its cap)
   waits for his word there.
3. One outside open-source library for the second job, named with source and size when it is chosen.
4. Each run and its cap: the first campaign on Opus (about 0.6 B, priced again after the shake-down); the second on a
   model with a 1,000,000 window (about 0.8 B); the whole-job test.
5. Trial sessions on Opus (the routes send kind "test" to Haiku or Sonnet).
6. A shared branch for the tester's files and results.
7. On the build side: the repairs to the hand-over (what a fresh window is given; the drain, the restart, the forced
   entry), and who builds them.

## After the close (11 December 2026)

- He asked here for the state of all the work (the kit, the positions and graph work, the session tree). Answered from the newest state and result files of each line, nothing rerun. Counted before that answer: 14.95 M of the 15 M cap (once per message id).
- He then typed "go". Passed on verbatim, with what it does not give (no cap named; stage 1 a separate word and cap), to the latest coordinator of the tester build (session b724b70d) for the next piece listed in STAGE-0-RESULT.md, and to the coordinator of the formula work (session b22e5b93) to weigh for its next stage. Each names its size to him before spending. Nothing was started from here.
- This session is past its cap on those two direct messages of his: about 16 M (an estimate: the count above, then about 0.15 M a request).

DONE
