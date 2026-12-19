# State: the formula's repair stage (C0 of the formula paper's plan)

Session b22e5b93

Cap 20.8 M tokens

Kind orchestrate, Opus. Started 11 December 2026, 08:47 UTC, on the owner's go-ahead: he answered "Yes, start it" to
"Start the formula's repair stage here under a 10 M token cap?". The cap line counts this coordinating session from its
first message, as the fan-out gate does: 10.80 M spent before this stage (counted at 08:47 UTC, input + cache writes +
cache reads + output, once per message id) plus the 10 M he agreed. The earlier job's file is
`research-tree/build/FORMULA-PAPER-FINISH-STATE.md` (left unchanged from here on, so that this file is the newest that
names this session).

Deliverable: `research-tree/build/units/formula-paper/REPAIR.md` (ends DONE): the formula repaired for each finding of
the stress and stressed again by the same programs plus the left-one-job-out test. What C0 repairs, when it passes and
when it stops: `research-tree/build/FORMULA-PAPER-PLAN.md`, section 2f and the C0 lines of sections 3, 5 and 6. Then the
owner's page updated with the result, and the report to him. No model test, no pipeline run, no install, no commit.

## Plan and prices (tokens)

| step | helper | kind, model | output | expected | limit | stop at |
|---|---|---|---|---|---|---|
| 1 | repair | analyse, Opus | REPAIR.md, `formula-v2.mjs`, the stress run again | 4.5 M | 6 M | 50 calls |
| 2 | the page's writer, continued | build, Sonnet | the page's stress parts updated | 1 M | 1.5 M | 8 calls |
| all | this session | orchestrate, Opus | the brief, the check, the report | about 2.5 M | | |

Expected about 8 M of the 10 M. The repair's expected figure: the stress helper of this job took 3.16 M for points 1 to
4 and 6 and the rival-formula helper 1.95 M (both counted from their transcripts); C0 does both again on a changed
formula, plus the derivations. Brief: `research-tree/build/units/formula-paper/briefs/C0-REPAIR.md`.

Meter, 11 Dec 08:47 UTC: weekly all models 39 %, weekly Fable 48 %; the five-hour window had reset (not listed).

## Progress

- 08:47 UTC: meter read; counted; this file and the brief written.
- 08:48 UTC: the repair helper started (foreground). It handed back at about 09:03, stopped by the window hook at 248 K
  (a helper's line is 233 K), 26 of 50 calls, 3.21 M. Done: `formula-v2.mjs` with every repair (a) to (f) and guards
  that refuse the eight bad inputs; its two self-checks pass (as built with spreads at 0 it matches formula.mjs to
  1.7e-8); the refit from places alone, nothing left out: 1.74, 1.44 without e1 (were 1.75 and 1.45); the large-job
  limit as repaired, b (1 - rho)/(u_bot (1 + w)), rho 0.056: at 50/16 1.37, 3.11, 6.12, 4.49 by kind; at 16/4 0.34,
  0.78, 1.96, 1.12; as built 0, because the share of jobs handed back falls to 0. Not done: limits-v2 written, not run;
  rivals-v2, setup-v2, sweep-v2 not written; the three pass tests not decided; two open cases named, not written out.
  REPAIR.md is its checkpoint, with "What is left".
- 09:04 UTC: counted 14.67 M of the 20.8 M (this session 7.04 M; the three helpers 1.95, 2.47 and 3.21 M); 6.13 M left.
  Next: one continuation helper (Opus, analyse; limit 3.5 M, 35 calls) from the checkpoint; then the page; then the report.
- 09:05 UTC: meter weekly 40 %, Fable 48 %; the continuation helper started (foreground). It handed back at about
  09:22, 26 calls, 2.62 M: REPAIR.md ends DONE. C0 passes all three tests: sweep-v2 found 0 kinds of nonsense (540
  evaluations outside the range refused); every limit equals its theorem, the part 9 law's difference beyond depth 1
  written into the formula, 480 of 480 simulated schedules inside the bound; left-one-job-out error, root mean square
  over all eight runs, 1.8006 after against 1.8052 before (bar 1.81: passes only just), 1.531 with e1 out. The sweep
  showed two number faults in `formula-v2.mjs` (H now through logs; the rounds near rho = 1), both repaired there and
  every program run again. Speed-up with the front and rounds out at 3,000 places, design 50/16: 1.32, 3.05, 6.48,
  4.18 by kind (were 1.00, 2.31, 5.80, 3.35); as built 16/4 unchanged at about 0.11 to 0.98, and per finished job
  0.01 to 0.08, since at 3,000 places it hands back about one job in eleven. Break-even at 50/16, linked: 906 places
  (was 1,637).
- About 09:23 UTC: the writer, continued, updated the page (version 3): the stress card, the C0 box (done, passed, 7.2
  M measured), "What the stress found" and "What is not known". A headless Edge screenshot at 1870 x 1300 shows it
  whole, nothing cut.
- 09:24 UTC, done: counted 19.41 M of the 20.8 M cap; the stage used 8.61 M of the 10 M agreed (before the report).

## Not done here

- The two cases no source settles stay open (REPAIR.md writes them out): how a job the kit as built does not hand back
  gets finished; where a schedule with no barrier sits inside its bound (the spread of look and check times settles it).
- The band's sampling near rho = 1 was not repaired (no run reaches there).
- The hypothesis document is unchanged; its new version waits until the owner has seen the repaired formula.
- No journal records; nothing committed.

## After the report

A sibling session (the session tree's next step) relayed that the owner typed "go" there after a status that named the
formula's next measurements; it said itself that reading this as his word for the formula was its reading, not his
sentence. Not taken as his go-ahead here: nothing started, nothing spent on it beyond this note and the question. The
next stage (preparing stage C for the teammate here, about 10 to 20 M tokens by the plan; her cheap runs first, the
plain-session runs last) and a cap of 20 M were put to him in this session's next-step box. A yes there is a turn he
types here, so a fresh session can then be started for it (this session's window is near its line). The repair stage
closed at about 10 M of the 10 M agreed, by estimate from the last count (8.61 M at 09:24 UTC plus about five messages).

Then the positions design session relayed his verbatim answer "Yes, start them" to its question "Have the formula
session start the plain-session runs on hour-long jobs?", after it told him a yes starts "twelve runs of plain Claude
Code on eight hour-long jobs from three public code bases, about 0.2 to 0.6 billion tokens, on your teammate's machine".
So his word covers C2 and what the plan's section 4 prepares here for it (job list with public URL, base commit,
request text, judging tests and fetch command; run protocol; logging; the sealed "Before C2" predictions; where to
push), not C3 to C6, the build, D, E or F. No cap was named. Priced here: about 5 to 10 M (a Sonnet run helper to
choose and describe the eight jobs from the large-job count, by the count helper's measured 1.01 M; a Sonnet writer for
protocol, logging and predictions, about 1 M; computing each job's band with formula-v2 by programs; a fresh
coordinating session about 2 to 4 M). The cap put to him: 10 M. Sealing the predictions is a commit on his line, put to
him on its own before it is made. Order the runs so that the first two already show whether b holds over an hour (the
plan's last-third against first-third prediction). Nothing started; a fresh session does it after his answer here.

His words here, 11 December 2026, verbatim: "teammates runs are lost". Read as: the raw evidence of her eight kit v3
test runs (the per-request logs her branch's ignore file kept on her machine) is gone for good. What follows, for the
session that prepares the C2 packet (it revises the plan file and the page; this session's window is near its line):
- C1 drops out of the plan and the page: no per-request logs of the eight runs will come, so no refit on them. Nothing
  done so far is lost: the fit, the stress and the repair used only the reports she pushed (her branch, aba7737c).
- What C1 was to give (the look's 33 s and the wave's 29 s, implied and never seen; per-request times) comes only from
  new runs: the session side from C2, the kit side from C4 and C6.
- The packet requires each run's logs and transcript pushed to her branch as soon as the run ends, raw evidence
  included (not under an ignore rule), so that a lost machine loses nothing.
- If he meant instead that she cannot run anything, the plan changes much more (C2 and the rest would run here); his
  answer to the cap question, or his correction, settles which.

## The C2 packet: handed to a fresh session

His answer here, 11 December 2026, verbatim: "Yes, 10 M cap" (to "Prepare the C2 packet for your teammate here, capped at
10 M tokens?"). Meter at the start: weekly all models 43 %, weekly Fable 51 %. This session's window was about 282 K,
near its line, so the stage went to a fresh coordinating session (Opus, kind orchestrate), "formula-c2-packet", with
the brief `research-tree/build/units/formula-paper/briefs/C2-PACKET.md`; it keeps its own state file and the cap of
10 M. The tier hook refused the first two starts (the title must begin with the kind; the model must be passed); the
third started. This session's own messages after the repair's report (two relayed messages, the lost-runs note, the
brief and the start) came to about 2 M by estimate, outside both caps; this session starts no more helpers.

The packet session ended its turn waiting on the owner. Its report: the packet is ready (eight jobs from Hono, Vue core
and Black, the order of the twelve runs, the run rules, logging with a push after every run), the page updated, about
5.7 M of its 10 M used, nothing run. Checked here: commit 30425c33 on bilal/build, "Formula paper C2: the predictions
sealed before the plain-session runs", holds one file, `c2-packet/PREDICTIONS.md` (100 lines); the session had put it to
him as an "approve:" question first (his answer not read here); `c2-packet/` holds JOBS.md, LOGGING.md, PREDICTIONS.md,
PROTOCOL.md, README.md and the folders jobs, tools, work. Whether the commit is pushed was not checked (its report says
not). What it waits on is in that session. Checkpoint: this session's window reached the hook's line (302 K against a
checkpoint at 297 K and a hard line at 333 K); further work on the formula paper starts in a fresh session from the
packet session's state file and this one.

Correction, relayed by the positions session (for information; nothing asked here): the owner handed it the teammate's
raw kit run logs on 11 December at about 11:05 UTC, after his "teammates runs are lost". Unpacked as read-only evidence
at `C:/Users/User/Documents/projects/research-runs/teammate-raw-2026-12-11/kit3-final-fomi-raw/` (147 MB): runs f1-r1,
f2-r1, f3-r1 and f3-r2, each with `kit/facts.jsonl` (one record a request) and `kit/streams/`, the stock transcripts and
the judge files. The two outside projects' runs are not in it. So C1 is possible again for those four runs, and the
plan's and the page's "C1 removed" (written by the packet session from this file's note) is out of date for them. C1
was put to the owner as a card in the positions session ("analyse: her kit logs, formula inputs measured", Opus, 10 M;
it would write `units/formula-paper/C1-LOGS.md` and `FORMULA-C1-STATE.md`); it runs only if he starts it. A session
that runs C1 or revises the plan looks for those two files first.
