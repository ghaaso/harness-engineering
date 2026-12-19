# How fast a plain Claude Code session works on test jobs in code the models have not seen: first wave (12 December 2026)

Brief `research-tree/build/briefs/KIT-PLAIN-UNSEEN-2026-12-12.md` (stage 3a, first wave); state
`research-tree/build/KIT-PLAIN-UNSEEN-STATE.md`; jobs `research-tree/build/units/kit-jobs/PACKET.md`. Session 59cbdb4c
(Sonnet, kind run, a leaf). The timed session is plain Claude Code, Opus 5.5 at the shipped default effort, the runner
and settings of 11 December (`PACE.md`). The run's record, transcript and tree are outside this repository; projects are
named here by their letters only. Marks: [m] measured here, [c] computed from a measurement, [mine] my reading.

**This measures one input of the formula on one job. It does not test the formula or the pipeline (nothing is built).**

## The answer

- **A-W8 was done in 21.5 minutes, well inside its 41-minute cut.** The session finished by itself and the job's judge
  passes: **688 of 688** judge tests (584 server, 104 web) [m]. The pace is **b = 1.50 seconds a counted place**
  ((1,290 s − 150) / 758 places) [c]. Beside the anchor on well-known code (Hono 1.34 s, Vue core 2.23 s, 11 December)
  that is the same pace, not slower.
- **Verdict by the brief's rule: undecided.** b is below the job's lower line (2.1 s a place), so it does not pass at
  the favourable share; 1.83 times b is 2.75 s, above the lower line, so one run cannot rule it out either. The lower
  line lies inside the range two plain runs of one job have differed by. No second run was made (the brief says price it,
  not run it): about 21 minutes and about 31 M tokens if it goes as this one did; up to 41 minutes and about 59 M at the
  same rate if it goes slower.
- **The prediction is refuted for A-W8.** It said not finished at the cut, with a pace between 3 and 12 s a place. The
  session finished at half the cut at 1.50 s, 2 to 8 times faster than predicted.
- **B-W2 was not run.** By the brief's rule a second run starts only if the tokens spent plus its cost fit under 61 M;
  they do not (below). It is the first thing for the owner's word.

## The run

| | A-W8 |
|---|---|
| started, ended (UTC) [m] | 12 Dec 17:13:18, 17:34:48 (the session stopped by itself; the 41-minute cut did not act) |
| T, runner's wall time [m] | 1,290.0 s (21.5 min); the transcript's own span 1,282 s |
| counted places n_s (packet) | 758 |
| **b = (T − 150) / n_s** [c] | **1.50 s** (1.49 s by the transcript's span) |
| time to the first edit [m] | 98 s (the formula assumes 150 s) |
| judge | **FINISHED, 688 / 688 judge tests pass**; the session's own last test runs: 1,435 server and 289 web tests pass |
| tokens [counted, once a message id] | **30.70 M**: cache reads 29.86 M, cache writes 0.62 M, output 0.21 M, input 332 |
| turns, answers | 112 turns, 69 answers; **it started 3 helper sessions of its own** (8 agent calls), counted in the tokens |
| changed against its start state [m] | 30 files, +3,762 / −658 lines (27 existing files, 3 new; 17 of the 30 under the server tree); the place count was not run on the tree |
| split of time [m, `kit-own-pace/own-pace.mjs one` on the transcript] | in the model's own work **840 s (65 %)**: thinking 388, writing edits 324, reading 29, text 27, producing commands 54, producing helper calls 18; in commands and waits **442 s (34 %)**: tests 431, other shell 10.5; 6 s unexplained |
| test runs / wrapper calls | 16 test runs by the program; 19 calls through the container wrapper, 570 s summed (calls of its helpers overlapped, so the sum is not subtracted from T) |
| verdict by brief section 3 [c] | **undecided** |
| prediction (brief section 5) | refuted |

Checks on the transcript: no web call, no install or fetch, no container started outside the wrapper, no read or write
outside its own folder (searched for the packet, the repositories, other runs and records: none). Before the run, without
a model: the prepared tree fails the judge (0 of 688 pass, 452 not collected; the whole check took 143 s) and the cut
ended a dummy session and its child process in 3 s. Other load during the run: 22 to 24 processes of the app and other
sessions, no container of this work but the run's own.

## Why not B-W2: the count

Tokens counted at the end of run 1: the run 30.70 M, this session about 7.8 M (its window is re-read at each call; the
brief expected about 4 M), together **38.5 M of 61 M**. The brief's rule for run 2: tokens spent + 0.71 M a minute × 44
minutes + 2 M = 71.6 M, over; cut at 34 minutes: 38.5 + 24.1 + 2 = 64.6 M, still over. So the brief says stop after
run 1, and this is what was done. Run 1 spent 1.43 M a minute, twice the 0.51 to 0.71 M of 11 December, because the
session ran helpers; a B-W2 run at that rate would cost about 63 M for 44 minutes, at the pace of run 1 (about 20
minutes) about 29 M.

## What this wave cannot show

- **One run on one job.** Two plain runs of one job have differed 1.83 times in b; this b has no spread yet, and the
  verdict is "undecided" because of that. B-W2 has no number at all.
- **The run finished, so b is a pace, not a bound.** (A run cut at its limit would only have given a bound.)
- **The tests are given.** The session sees the end's tests and what it must pass; the packet says so.
- **The code is unseen, its habits are not.** Most of this code was written by Claude sessions; the models' own style
  may make it quicker to write than a stranger's code. The base also holds design documents of the work (15 in A-W8).
- **The session used its own helpers.** That is plain Claude Code's behaviour, so b is the pace of such a session; the
  tokens (30.7 M for 21.5 minutes) include the helpers and are about twice the earlier rate a minute.
- **One machine, one account, one model and effort.** The places n_s are the packet's count on the authors' end, not
  recounted on this tree; the judge passes, so the work is complete as the tests see it, but lint, type checks and the
  mobile and ops tests are outside the judge (packet).
- **Not a test of the formula or of the pipeline.** It gives the plain session's seconds a place on one job; whether a
  split of the job pays is not shown here.

## For the owner's word

1. **B-W2's timed run.** It needs a session of its own with room of about 35 to 65 M tokens (about 29 M if it goes like
   this one, up to 63 M at the cut), apart from this one, whose window is spent on re-reads. Without it the wave has one
   job of two.
2. **A second run of A-W8**, about 31 M tokens, only if the undecided verdict has to be settled before the pipeline's
   first run; the brief does not ask for it.
3. Nothing was committed, deleted or downloaded.

---

# Second part: B-W2, the second run of the first wave (12 December 2026, 18:22 to 18:57 UTC)

Brief `research-tree/build/briefs/KIT-PLAIN-UNSEEN-B-W2-2026-12-12.md` (with the first brief unchanged); state
`research-tree/build/KIT-PLAIN-UNSEEN-B-W2-STATE.md`. Session aadb3826 (Sonnet, kind run, a leaf), a session of its own,
cap 55 M tokens. Same runner, binary, model (Opus 5.5, shipped default effort) and settings as run 1; the stops were the
session finishing, 34 minutes, or 49 M tokens counted by a watching script each minute (tried on a dummy before the run:
it counted once a message id and stopped the dummy process when the sum passed the limit). Marks as in the first part.

## The answer

- **By the brief's letter: not finished at the 34-minute cut, so it passes at the favourable share** (b above 1.8 s a
  place [c]: (2,040 − 150) / 1,039 = 1.82 s). The judge on the tree at the cut: **3 of 445 pass** (14 fail, 428 not
  collected because a module did not load) [m].
- **But the run does not show a pace, and I do not rest the verdict on it.** The session did not work for 34 minutes. It
  handed three slices to three helpers started in the background, ended its own turn at **6.6 minutes** (a message "when the
  agents finish I'll merge their work"; it had also asked to be woken in an hour), and Claude Code's non-interactive mode
  waits only 10 minutes for background helpers, then stops them. It stopped all three at **16.6 minutes** (12 Dec 18:39:08
  UTC), mid-work, and the main session was not woken again: **no model call, helper or main, happened for the last 17.4
  minutes**; the process was only ended by the cut. Its own message at the end: "Background tasks still running 10m after
  the last turn ... stopping them". In a session someone watches, the helpers would have gone on and woken the main
  session. So 34 minutes is a cut of a stall, not of work: from the pace's side all that is known is that **16.6 minutes
  of work did not finish the job** (b above (996 − 150) / 1,039 = 0.81 s, a bound far below the 1.6 s line, so it decides
  nothing). [mine, from the transcripts' time stamps]
- **Verdict I give: undecided, the run spoiled by the set-up (the wait limit of non-interactive mode), not by the
  session.** The letter's "passes" is recorded beside it and should not be counted as a job that pays.
- **The prediction** (finishes before its cut, 1.0 to 1.8 s a place) **is refuted by its own words** (not finished at the
  cut), but for a reason that says nothing about the pace.

## The run

| | B-W2 |
|---|---|
| started, ended (UTC) [m] | 12 Dec 18:22:31.9, 18:56:32.1: **the 34-minute cut ended it** (exit 1); last model activity 18:39:08 |
| T, runner's wall time [m] | 2,040 s (34.0 min); **time in which anything worked 996 s (16.6 min)** |
| counted places n | 1,039 (packet) |
| b (the brief's rule) | above 1.82 s at the cut [c]; above 0.81 s by the time worked [c] |
| time to the first edit [m] | 312 s (first Edit or Write call); 329 s by the pace tool |
| judge on the tree at the cut [m] | **NOT FINISHED, 3 of 445 judge tests pass**, 14 fail, 428 not collected (start state: 0 pass) |
| tokens [counted once a message id, by the watcher and again by `c2-tokens`] | **31.81 M**: cache reads 30.68 M, cache writes 0.93 M, output 0.20 M, input 388; main session 2.81 M, its three helpers 29.00 M |
| turns, helpers | main session 32 answers; **3 helpers of its own**, all background, Opus 5.5; all stopped by the harness at 16.6 min |
| changed lines [m] | main tree: 3 files, +5 / −3. Unmerged in the helpers' own work folders: one 8 files +780 / −2, one 3 files +836, one nothing. The place count was not run on the cut tree |
| split of the main session's own time [m, `own-pace.mjs one`] | its turns lasted 395 s: tests 163 s (4 wrapper calls, 9 test runs), thinking 118 s, producing helper calls 51 s, producing commands 36 s, writing edits 11 s, reading 3 s, other commands 4 s. The helpers' 11.7 minutes ran beside it and are not split |
| the token stop | not reached (31.81 M against 49 M) |

Checks on the transcript: web tools denied (none used); every command through the container wrapper; no read or write
outside the run's own folders was looked for beyond the path of the three helper work folders, which sit in the run root.
The start state was the one the packet proves: the work folder was prepared by a duplicate session at 17:59 UTC, before
the run, and a fresh preparation gives the same tree (compared by tree hash); its request file begins with the job's
request word for word.

## The two jobs side by side

| | A-W8 (first part) | B-W2 |
|---|---|---|
| counted places | 758 | 1,039 |
| the session finished | yes, 21.5 min | no; stopped working at 16.6 min, process cut at 34 min |
| judge | 688 of 688 | 3 of 445 |
| b | **1.50 s** a place | no pace (bound above 0.81 s of work, above 1.82 s by the letter) |
| lower line / dearer line | 2.1 / 2.8 s | 1.6 / 2.2 s |
| tokens | 30.70 M, 3 helpers | 31.81 M, 3 helpers (29.0 M of it in them) |
| verdict by the brief | undecided | passes by the letter; **undecided in my reading** |
| prediction | refuted (finished) | refuted by its words, not by a pace |

## What it means for the plan's "stop or go 3" (at least two jobs pay) [mine, a reading, not a ruling]

Neither job has shown that it pays. A-W8 is undecided (b under its lower line, one run). B-W2 has no usable number:
a "pass" that comes from the non-interactive wait limit would count a job that pays because of a tool's limit. Read
strictly, the wave gives **no job that pays and one that has not been measured**, so go 3 is not reached and not refuted.
What the two runs do show: on this code two plain Opus sessions started three background helpers each, and A-W8's went
through at 1.50 s a place; the job's slices were handed to helpers that needed more than 12 minutes each.

## What this wave cannot show (in addition to the first part)

- **B-W2's pace.** The session was stalled for half of the cut by the wait limit of non-interactive mode; the run
  measures that limit, not the work.
- **That B-W2's plain session would be slower than 1.6 s a place.** At 16.6 minutes the helpers had written about 1,600
  lines in their own folders (one of the three nothing) and nothing was merged; nobody knows how long the rest would take.
- **Whether lifting the limit changes the run.** The message names it (`CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS=0`); the
  runner strips every `CLAUDE` variable from the session's environment, so the run had the default 10 minutes. Setting it
  is a change to the set-up that I did not make.
- One run, the tests are given, the models' own habits, one machine, as in the first part.

## What is left of the cap, and what needs his word

Tokens: the run 31.81 M plus this session about 5.7 M so far: **about 37.5 M of 55 M** at the end of this note, about 17 M
left. A second B-W2 run is not started: at this run's rate (1.9 M a minute while helpers work) a run to the cut costs up
to about 65 M, at run 1's pace about 29 M; neither fits the room left.

1. **A clean B-W2 run**: the same set-up with the wait limit of non-interactive mode lifted (one environment variable in
   the runner), a session of its own with room for about 29 to 65 M tokens. Without it the second job has no number.
2. A second A-W8 run only if its undecided verdict must be settled (about 31 M).
3. Nothing was committed, deleted or downloaded. My own files: the watcher `tools/unseen-token-watch.mjs`, this part,
   and the state file. Run records, transcripts and trees: outside the repository, `research-runs/kit-plain-unseen-records/02-B-W2/`.

DONE
