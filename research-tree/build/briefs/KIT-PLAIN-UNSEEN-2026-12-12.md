# Brief: plain sessions timed on two test jobs in his own code (stage 3a, first wave; 12 December 2026)

Written by the kit's coordinating session (app id local_048f2abc-a931-4c79-aa50-2db2fa667a0f) at 14:10 UTC.
Kind run, model Sonnet, effort high; a leaf: no helpers. The timed sessions are plain Claude Code on the model and
effort of the runs of 11 December (`research-tree/build/units/kit-plain/PACE.md` names them), so that the paces
compare with the anchor's.

token limit 61 M (expected about 55 M, basis r57-0173)

(The limit is the plan's rule: 0.6 M a minute of plain session, measured on 11 December at 0.51 and 0.71 M a minute
in `PACE.md`, for the 41 + 44 minutes of the two cuts below, 51 M, plus 10 M. Expected: both runs go to their cut,
and a Sonnet runner whose tools exist takes about 4 M, r57-0173.)

## 1. His words (verbatim; they outrank this brief)

In section 1 and section 9 of `research-tree/build/KIT-PLAN-TO-THE-END-2026-12-11.md` and in section 1 of
`research-tree/build/briefs/KIT-CUT-MEASURE-2026-12-11.md`. In short, none of it replacing those words: every test
on code the models have not seen; no test on a job a plain session does in minutes; a job is never chosen or
explained by its hours; a thing is named by what it is; do not stall.

## 2. What is measured, and why now

The one fact the whole plan waits for: on code the models have not seen, is a plain session slow enough for a job
to pay? Stage 2 made five jobs with proved judges (`research-tree/build/units/kit-jobs/PACKET.md`: read it in full;
its table gives each job's counted places, whole check and the pace it needs). No model has been timed on them.
This wave times one plain session on each of two of the three large jobs. It decides the gate for each and gives
the first pace on such code beside the anchor's 1.34 s a counted place on well-known code.

## 3. Which jobs, in what order, and where a run is cut

- **A-W8 first, then B-W2**: the two large jobs that cost least to decide, one from each repository.
- **The cut**: a run ends at the first of: the session finished; **41 minutes for A-W8, 44 minutes for B-W2** from
  the request (the minutes of the job's dearer pass line, the 31 % column of the packet's table). Ground: the gate
  needs only "slower than the line". A run to the end of a slow job cannot be carried this week: at the middle of
  his own long tasks, 21 s a place, A-W8 alone would be about 265 minutes and about 160 M tokens.
- **The verdict for a job**, written in advance (b = (T - 150) / n seconds a counted place, n from the packet):
  - not finished at the cut: **passes** at both shares (b is above 2.8 s for A-W8, 2.2 s for B-W2);
  - finished and the judge passes: b is known. 1.83 times b below the job's lower line (2.1 s A-W8, 1.6 s B-W2):
    **out**. b at or above the lower line: **passes at the favourable share only**. Between: **undecided**; price a
    second run in the result, do not run it;
  - finished by the session's own word but the judge fails: recorded as not finished at that time; no second try.
- **At a cut**, on the tree as it stands: run the job's judge once and record how many judge tests pass; record
  the changed files and lines. Do not run the place count on a cut tree (it needed a repaired copy and 16 GB).
- **The split of the run's time**: the share in the model's own work and the share in commands and waits, by
  `research-tree/build/units/kit-own-pace/own-pace.mjs` if it reads the run's transcript, else from the
  transcript's time stamps; say which.
- **Run 2 starts only if** run 1's record is clean (the session started, edited, the judge ran) and tokens spent
  plus 0.71 M a minute for run 2's 44 minutes plus 2 M stay under the cap. If they do not, cut run 2 at 34 minutes
  (its lower line's minutes) and say so; if that does not fit either, stop after run 1.
- A session that declines or stops without working: record it, try once more, then stop and report.

## 4. Set-up and one run

By sections 4 and 5 of `research-tree/build/briefs/KIT-PLAIN-PACE-2026-12-11.md`, with the job folders of the
packet in place of the first packet's (outside every repository:
`C:/Users/User/Documents/projects/research-runs/kit-jobs/packet/`, one folder a job with `JOB.md`, `REQUEST.md`,
`prepare.sh`, `judge.sh`, `given.txt`, `removed.txt`, `known-failing.txt`, `recipe.md`; shared scripts in its
`tools/`; the runner and the rest in `research-tree/build/units/kit-plain/tools/`). Read first what went wrong on
11 December: `research-tree/build/KIT-PLAIN-PACE-STATE.md`. Read the packet's state file for what is still rough
(`research-tree/build/KIT-JOBS-PACKET-STATE.md`, its last entries: A's `recipe.md` bodies describe unrun steps;
what ran is `tools/a-lib.sh`).

- The request is the job's `REQUEST.md`, word for word, on standard input (never on the command line).
- The working copy is made by the job's `prepare.sh`: the base with the end's tests laid over it, no later history.
  The design documents already in the base stay as they are. Web tools denied. Tests run in the job's images with
  the network off. The images exist: no download and no install; if one is missing, stop and list it.
- One timed run at a time, nothing heavy beside it, the PC held awake, the run a tracked background task, no
  polling. Times from the transcript's stamps, tokens counted once a message id from the transcript.
- Check the set-up before run 1 without a model: `prepare.sh` gives a tree on which `judge.sh` fails the judge
  tests, and the cut really ends a session (try it on a dummy command).

## 5. The prediction, sealed before run 1

Written here by the coordinating session; this file's SHA-256 is in `research-tree/build/KIT-POSITIONS-STATE.md`
before the run starts. [its reasoning] Both jobs are **not finished at their cut**: the pace on this code lies
between 3 and 12 s a counted place, 2 to 9 times the anchor's 1.34 s. Ground: the recall paces on well-known code
were 1.34 and 2.23 s [measured]; his own long tasks ran at 21 s at the middle with about half the time in commands
[counted from his logs]; these sessions are given the end's tests, and in B design documents that describe the
slices. The prediction is refuted for a job that finishes before its cut.

## 6. The result

`research-tree/build/units/kit-plain/PACE-UNSEEN.md`, last line `DONE`: for each run the record (start, cut or
end, tokens, turns, time to the first edit, judge tests passing, changed lines, the split of time), the verdict by
section 3, the prediction beside it, and what the wave cannot show (one run a job; a cut run gives a bound, not a
pace; the tests are given; the code's habits are the models' own; one machine). Projects are named by their
letters only: no name, path, identifier, commit hash or code of his products in this repository; the runs'
transcripts and trees stay outside it.

## 7. Limits

He may be away: open no question dialog; what needs his word goes in a short list at the end of the result. You
share this checkout: touch only your own files, commit nothing, never stash, reset or switch branches. His other
repositories are never changed: work on the copies `prepare.sh` makes. State file
`research-tree/build/KIT-PLAIN-UNSEEN-STATE.md` (first lines `Session <first 8 characters of your session id>` and
`Cap 61 M tokens`), written before anything else and brought up to date after each run, before the next starts.

Your last message is for the owner: at most six short lines in plain words, at most three numbers, each thing named
by what it is; no file paths, no record ids, no project names.

DONE
