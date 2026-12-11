# State: finishing the formula paper's stages A and B, and the plan for C to F

Session b22e5b93

Cap 13.1 M tokens

Kind orchestrate, Opus. Started 11 December 2026, 00:45 UTC, from the section "Hand-over" of
`research-tree/build/FORMULA-PAPER-STATE.md`, whose coordinating session reached its window's hard line. The owner's
words: `research-tree/build/units/formula-paper/OWNER-WORDS.md` (verbatim; they outrank this file and every brief).
No model test, no pipeline run, no install, no commit.

Deliverables: `research-tree/build/units/formula-paper/STRESS.md` ends DONE (point 5, the rival formulas left one job
out, run); `research-tree/build/FORMULA-PAPER-PLAN.md` written whole; the owner's page published privately; the report
to him, the answer first.

## The cap

The job's cap is 30 M. Counted from the transcripts at 00:50 UTC (input + cache writes + cache reads + output, once per
message id, by a scratch script): the previous coordinating session and its five helpers, all finished, 16.82 M (that
session 8.70 M; the two collectors 1.01 M and 0.54 M; the position analyst 2.39 M; the stress 3.16 M; the large-job
count 1.01 M). The hand-over's estimate was about 20 M. Left: 13.18 M, written above as 13.1 M; it covers this session
from its start (1.27 M at the count) and its helpers.

## Plan and prices (tokens)

| step | helper | kind, model | output | expected | limit | stop at |
|---|---|---|---|---|---|---|
| 1 | rival formulas | analyse, Opus | STRESS.md section 5 and its answer; DONE | 3 M | 5 M | 35 calls |
| 2 | writer | build, Sonnet | the plan file; COUNT-LARGE.md's tables; the page | 1.8 M | 4 M | 45 calls |
| all | this session | orchestrate, Opus | the report | about 4 M | | |

Expected in all about 10 M against 13.1 M. The rival-formula helper's expected figure is taken from the stress helper of
this job (3.16 M for points 1 to 4 and 6, counted), below the median Opus analyse helper of hc1-0110 (8.1 M) because
point 5 is one point with its method already written. The writer's figures are its brief's. Step 2 starts after step 1
ends, because the plan's stage C0 depends on point 5's result.

Meter, 11 Dec 00:50 UTC: five-hour 25 %, weekly all models 38 %, weekly Fable 47 %.

## Progress

- 00:50 UTC: read; meter read; transcripts counted; the large-job count's three logs end with DONE (Black 00:12, Hono
  00:09, Vue core 00:19), its tables not yet written (the writer's step 0); this file written.
- 00:52 UTC: the rival-formula helper started (foreground). It handed back at about 01:05: STRESS.md ends DONE, section 5
  written, programs and outputs in kit-sandbox (`scripts/v2/formula/stress/rivals.mjs`, `runs2/formula/stress/rivals.md`
  and `.json`). No rival predicts the left-out jobs better than the formula, with or without e1 (root mean square
  left-out error: the formula 1.81, the better two-number curve 2.52; with e1 out 1.54 against 2.88): D174's clause is
  not met. The formula's left-out error 1.81 against FIT.md's 1.75 in sample. f3 cannot be left out without a way round
  (a wave time of -79 s, held at 0). Its transcript: 1.95 M.
- 01:06 UTC: meter five-hour 28 %, weekly all models 38 %, weekly Fable 47 %; counted: this session and its helper
  4.48 M of the 13.1 M. The writer started (Sonnet, kind build; a general-purpose helper type so that it has the
  Artifact tool to publish the page itself).
- About 01:11 UTC: the writer handed back (24 tool calls, about 4 minutes). The plan file replaced whole (113 lines,
  ends DONE); COUNT-LARGE.md's tables written (ends DONE: 57 of 60 large jobs counted; three crashed in the count
  program, not looked into; `apply.mjs` failed on Hono's 786 MB record file, so the writer added a copy that reads it in
  pieces, `kit-sandbox/scripts/v2/formula/large/apply-stream.mjs`, the existing programs untouched); the page published
  privately, https://claude.ai/artifact/GY8kscwKh8y9mgubbjouXx (its first publish was refused once by the owner-report
  hook for the wording "No paper measures", reworded). The check, by a headless Edge screenshot of the page's file at
  1870 px: everything reads, except that the row of stage boxes ran past the right edge and cut the D2 box. Sent back to
  the writer as the one repair (no other change, republish to the same page).
- About 01:12 UTC: the writer republished (version 2: the stage boxes shrink and wrap, nothing else changed). A second
  headless Edge screenshot at 1870 x 1300 shows all seven stage boxes of the first row whole; nothing is cut.
- 01:13 UTC, done. Counted: this session 5.58 M, the rival-formula helper 1.95 M, the writer 2.47 M; 10.00 M of this
  file's 13.1 M. The whole job: 16.82 M + 10.00 M = 26.82 M of the 30 M cap. The report given to the owner.

## Not done here

- No journal records were added for these results (the brief did not ask for them, and nothing is committed): a session
  that commits these files adds them through the journal tool, or writes the commit's "No record:" line.
- The three large jobs that crashed in the count program were not looked into (COUNT-LARGE.md lists them).
- Every stage of the plan, C to F, waits for the owner's word and its own cap.
