# What we found (6 to 13 December 2026)

Each finding with how it is known and what it cannot show. Marks as in `README.md`: [m] measured, [c] counted or
computed (an estimate), [r] our reading, [q] quoted. The sections of `1-WHAT-WE-TRIED.md` named in brackets hold the
detail and the records.

## A. About a plain Claude Code session

**A1. It is fast per place, far faster than any design assumed.** 1.34 and 2.23 s a counted place on two long
open-source stretches, 1.50 on unseen code, 1.94 and 4.69 on Go jobs in your kit v3 logs; a 352-place, 2,472-line
change in 11.4 minutes with 113 tool steps. The designs had assumed about 180 s a place, and every prediction of the
pace made before measuring was refuted (4.4 to 10 s; 3 to 12 s; the emulator's 17.6 minutes for a job done in 4.5).
[m; 1.2, 1.5, 1.9, 1.12, 1.16]
*Cannot show:* more than one run a job; jobs where the end's tests are not given (they guide the session strongly);
work that needs thought rather than porting; any job a plain session needs an hour for (the longest timed: 26
minutes).

**A2. "It has memorised open-source code, and that is why it is so fast."** Two halves, with opposite evidence.
- *Recall is real on well-known code* [m]: on Hono the session wrote whole files from memory of the finished code
  within about 8 minutes; 23 to 53 % of the new names in nine blind plans were recalled from the finished code; on
  Black the session twice declined to reproduce the code of May 2019 as a safety stop. [1.11, 1.12]
- *Recall did not explain the speed on unseen code* [m, one run]: on A-W8, code written after the models' training
  data ends and never published, the pace was 1.50 s a place, inside the range of the well-known jobs (1.34 and
  2.23). [1.16]
- *Our reading* [r]: well-known repositories are unfit for measuring pace or plans, because they measure recall
  among other things; but on the one unseen job measured, the speed was there without recall.
*Cannot show:* one unseen run; the unseen code was largely written by Claude sessions in 2026, so its habits are the
models' own (a "seen style"); the end's tests were given; the base may hold documents describing the work.

**A3. It already splits big jobs by itself.** On both unseen jobs the plain session started three helper sessions of
its own, as Claude Code ships, and gave each a slice. [m; 1.16]
*So* [r]: "one plain session" is already a small tree of sessions; a kit competes with that, not with one window.
113 of 181 of the owner's own long stretches used helpers too [c; 1.13].

**A4. Its price with helpers is two to three times higher.** 1.43 M tokens a minute on A-W8 and 1.9 M a minute while
B-W2's helpers worked, against 0.6 M a minute for sessions without helpers on 11 December. Most of it is cache reads
of growing windows. [m; 1.16]

**A5. It does not slow as its window fills to about 200 K.** Median turn 4.1, 3.3 and 4.0 s by thirds of a run. One
session summarised its own window at 374 K after 98 minutes (364 K down to 38 K). [m; 1.5, 2.4]
*Cannot show:* runs longer than about 22 minutes were not measured for slowing.

**A6. Non-interactive mode stops background helpers ten minutes after the main session's last turn**, without waking
the main session. A runner that strips the parent's environment variables leaves this at its default. Setting
`CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS=0` lifts it. [m: one spoiled run, one dummy that proved the fix, tool version
2.1.337; 1.16]

**A7. On the owner's real long tasks the time is not in writing code.** Writing edits 9 % of the active time, the
model's own work 38 %, shell commands about half; 21 s a place at the middle. If only the model's work splits, the
ceiling is about 1.6 times (stretches over 30 minutes) and 1.4 (over 120). [c, from transcripts; 1.13]
*Cannot show:* whether command time is tied to places; a stretch steered by him is not one request handed over.

**A8. A job's kind moves a plain session's pace more than any repair moves the kit.** The emulator's sealed
prediction was inside its band for the units arm and refuted for the plain session (4.5 minutes against 17.6). [m, c;
1.7, 1.9]

## B. About splitting a job (the kit)

**B1. Kit v3 lost to a plain session**: 454.8 minutes against 102.3, 98.5 M tokens against 29.9 M, 5 of 8 jobs
handed back against 8 of 8. [m, your report; 1.2]

**B2. The kit as built was barely parallel and mostly waited.** 1.1 to 3.9 requests in flight of 16 allowed; each wave
wrote, then checked, then looked, never overlapping (84 s a wave); a write request spent 6.5 of its 11.3 s starting a
command-line process. [m; 1.5]

**B3. Rounds failed on a place left, not on places that did not fit.** 0 of 1,005 accepted place-rounds misfitted;
each failed round had one place left without an accepted change whose old text no longer built against the changed
plan; most places were left because the build charged a neighbour's crashing stand-in to them. A first reading of the
same logs said the opposite and was held for forty minutes. [m; 1.5]
*So* [r]: accepted places fit; the danger is a place that gets no accepted change.

**B4. The second model's look is cheap and catches most planted faults, but rarely finds real ones.** 5.7 s at the
median; planted faults: the look caught 29 of 38, programs 2, tests 5; real looks found a fault in 3 of 1,346 and 1
of 637. [m; 1.5]

**B5. Writers on different models fail together.** 33 of 92 places failed on all three models where 6.5 were
expected if independent. A second model is not an independent try. [m; 1.5]

**B6. How code cuts.** Ordinary changes are mostly one connected piece (median bound 1.29 by lines, 1.67 by places; a
quarter cannot be split) [c; 1.3]. Large jobs under real plans: the heaviest chain holds 0.8 to 0.9 % of the places by
the plans' own ties, but 28 to 43 % once the authors' links are added, nearly all through reads of shared state with no
declared type [m, c; 1.11]. Which figure a real run meets was never measured.

**B7. The account serves at least 50 requests at once and the provider does not slow; the local process start is the
limit.** About 7.5 finished requests a second on this PC, set by starting a command-line process per request. [m;
1.8]
*Cannot show:* sessions with tools side by side; Opus; widths above 50.

**B8. On one real job the split was 2.7 times slower with 4.2 times the tokens.** Its fixed parts (a planner and seam
check of 437 s, landings and a whole check of about 165 s) outweigh the parallel part (207 s) on a job a plain session
does in 268 s. [m, one job; 1.9]

**B9. To pay, a job needs a slow plain session and little through one hand.** For about 600 places: at most about 20
to 31 % through one hand and a plain session slower than about 3 to 5 s a place; from about 45 to 58 % through one hand
nothing pays at any pace tried. A task whose places are only a share w of its working time needs a speed-up on that
share of at least w / (w - 1/3), so at a third or less it never pays. No job measured so far was slow enough. [c;
1.10]

**B10. The prediction tools are off by about two.** The formula misses a left-out run by about 1.8 times; the
emulator by 2.36. Their figures at sizes that never ran can be off by that much. [c; 1.7]

**B11. No job has shown that splitting pays.** A-W8 is undecided by its pre-written rule, B-W2 has no pace, the units
test lost, kit v3 lost. The final pipeline (1.41 to 4.09 times on paper) was never built. [m; 1.2, 1.9, 1.16]

**B12. Designs lose mechanisms silently.** When the final pipeline was put together, 41 of 140 earlier decisions and
mechanisms were lost without anyone deciding so (51 of the kept ones survived only under another name). [c; 1.10]

## C. About the session tree

**C1. Its trial was judged on the wrong measure.** Every stage's deciding rule was tokens or time; context rot, the
thing the tree is for, was never measured. [r, from the record; 2.1]

**C2. The +48 % was partly faults.** About 12 to 37 of the 48 points are faults of the build and the test; two runs an
arm cannot carry such a figure. [c, estimates from the documents; 2.1]

**C3. The tester works.** Copies read the donor's cache; four futures run from one copy point; programs judge on checks
no session sees; checks are proved to fail on changed versions. [m; 2.3]

**C4. A test job must be long enough to fill the window.** Job one grew 6.6 K a feature; to reach compaction a step
must add about 30 K. The resized job grew 18.3 K a step and reached a summary at 374 K. [m; 2.3, 2.4]

## D. About the session tool

**D1. Built to an approved picture, it still was not useful.** Easier than Claude Code for 2 of 14 everyday jobs;
data the tool already held (tokens, plan steps, waiting questions, helpers) was not on the screen. [m; 3.1]

**D2. A port judged by "no worse than the old tool" hides waste.** The installed program used half a core at idle
from a 2 ms poll and full re-reads. [m; 3.1]

**D3. After the repair the picture checks are not settled.** 70 of 119 automatic checks held; the fifteen picture
checks held 0 of 15, and whether their input or the screens is at fault was not found. [m; 3.2]

## E. What went wrong in how we worked

Each of these cost tokens or a run. The fault list prepared for your test has 34 entries with guards
(`records/kit/6-unseen-code-test-packet/FAULTS.md`); these are the ones of the week as a whole.

- **Helper limits set in tokens are not kept.** A helper cannot see its own tokens; its window grows (450 to 620 K
  seen) and every call re-reads it, about 97 % of the tokens being cache reads. One piece spent 154 M against a 100 M
  cap this way, the whole piece 198 M. Limits by number of tool calls are kept. [m; 2.4]
- **Helpers guess their own spend at about half the real count.** Count from the transcripts, once per message id.
  [m, earlier in the record]
- **A wrong reading held for forty minutes.** Rounds were said to fail on misfits, from a summary of the logs; the
  failing checks' own output said otherwise. Read the failing output itself. [m; 1.5]
- **Facts went stale across files.** A figure overturned by a measurement lived on in briefs and state files that
  sessions read; one file of current facts was made for the kit, with a list of superseded figures
  (`records/kit/1-current-facts-and-plan/KIT-CURRENT-FACTS.md`, sections 5 and 6). [r]
- **Well-known repositories measured recall, not pace.** And one session stopped as reproduction. [m; 1.11, 1.12]
- **Predictions of a plain session's pace were wrong every time** (A1). Measuring first would have saved several
  designs built on a slow session. [m]
- **The same question answered in two windows started a duplicate run.** It was stopped; the run's start state was
  checked identical. [m]
- **A runner's clean environment hid a default** (A6). [m]
- **The designs were built before the plain baseline was measured.** Kit v1 to the final pipeline all assumed a slow
  plain session; the first measurement came on 10 December. [r]
- **Mechanisms dropped unseen when designs were joined** (B12). A count of decisions against the new design found
  them. [c]
- **Check runs left hidden browsers behind** (19 headless Edge processes, about 0.4 GB each, after one level run of
  the session tool). [m]

## F. What is not known

Stated as facts about the state of knowledge, not as work to do.

- Whether splitting one job across requests or sessions beats a plain session on any job. No job a plain session needs
  an hour for has been timed; the region of one to eight hours is computed only.
- A plain session's pace on code whose habits are not the models' own, without the end's tests given, and with more
  than one run a job.
- Which reading of how large jobs cut (0.8 % or 28 to 43 % through one hand) a real run meets.
- What plain Claude Code's own helpers give in speed against the same session without them, on the same job.
- Whether the session tree's fresh window keeps output quality up as a regular session's falls: stage 1 never ran.
- Whether the session tool's fifteen picture checks fail on their input or on the screens.

DONE
