# State: the formula paper, stages A and B, and the plan for stages C to F

Session 880b1a01

Cap 30 M tokens

Kind orchestrate, Opus. Started 11 December 2026 (10 December, 23:30 UTC) from a card of the positions session, which
is past its own cap. Deliverable: `research-tree/build/FORMULA-PAPER-PLAN.md`. With it:
`research-tree/build/units/formula-paper/POSITION.md` (stage A), `research-tree/build/units/formula-paper/STRESS.md`
(stage B), a private page for the owner, and the report to him. Nothing is committed.

The owner's words: `research-tree/build/units/formula-paper/OWNER-WORDS.md` (verbatim, copied by line ranges from the
two state files that first recorded them; they outrank this file and every brief).

## Read before planning

`CLAUDE.md`; `harness-kit/ORCHESTRATION.md`; the board; the memory notes on helper step limits and on gate tripwires;
`research-tree/build/KIT-FORMULA-STATE.md` (whole); `research-tree/build/KIT-POSITIONS-STATE.md`, section "The
formula, and the formula paper" (whole); the formula hypothesis (whole); `research-tree/build/KIT-RESULTS-2026-12-10.md`
(result 1); the audit's "The answer". The learning notes by their headings only: the helpers that use them read them.

## What I changed in the outline, and why

1. Stage B is two helpers, not one: the stress (Opus, kind analyse: every variable swept, the limits against the
   theorems, the rival formulas left-one-job-out, the refit on her logs) and the count of large jobs (Sonnet, kind run:
   the existing counting programs on whole pull requests and early history). The kinds of job differ and the routes put
   them on different models (CLAUDE.md rule 5); neither needs the other's result, so they run side by side
   (ORCHESTRATION section 2).
2. Stage A's collectors are two, split by framing: models and laws (the claim about the kind of pipeline) and
   pipelines and code changes (the claim about the pipeline, and the job side). Each collects the venues of its framing.
3. The stress also computes the speed-up with the front set to zero and the map of which demand binds where: his words
   of 11 December ask both ("minusing out the upfront cost"; "where the bottleneck it is, with on the point of the
   curve").
4. The large-job count takes jobs by a rule set before counting (the largest whole changes, and early-history windows),
   because only jobs that take a plain session an hour or more matter to him, and by the formula's own session rates
   such a job has about 350 to 2,300 places, which 2.1 % of the 900 counted changes reach.

## Plan and prices (tokens; expected from the measured role costs of hc1-0110; limits for the fan-out gate)

| wave | helper | kind, model | output | expected | limit | stop at |
|---|---|---|---|---|---|---|
| 1 | models collector | collect, Sonnet | `units/formula-paper/COLLECT-MODELS.md` and texts | 3.2 M | 4 M | 40 calls |
| 1 | pipelines collector | collect, Sonnet | `units/formula-paper/COLLECT-PIPELINES.md` and texts | 3.2 M | 4 M | 40 calls |
| 1 | stress | analyse, Opus | `units/formula-paper/STRESS.md` | 8.1 M | 9 M | 60 calls |
| 1 | large-job count | run, Sonnet | `units/formula-paper/COUNT-LARGE.md` | 1.4 M | 2.5 M | 35 calls |
| 2 | position analyst | analyse, Opus | `units/formula-paper/POSITION.md`, `READING-NOTES.md` | 8.1 M | 8.5 M | 60 calls |
| all | this coordinating session | orchestrate, Opus | the plan file, the page | about 6 M (see below) | | |

The meter reading of 23:58 UTC showed this session's own window at 212 K before any helper: each of its requests now
re-reads about 0.22 M, so it is held to about 14 more requests (the collectors and the analyst run in the foreground so
that their ends cost one wake, not one each; the plan and the page are written here, from the answer sections only,
since a fresh helper would first have to read the formula again). Expected in all about 29 M against the cap of 30 M;
the card's 24 M was below the measured role costs. The limits above, lowered from the briefs' first figures so that the
analyst's start fits under the cap, are the ones in the start prompts, which govern over the briefs' own lines. If the
analyst's start would still pass the cap, it waits for the stress or the count to end. Briefs:
`research-tree/build/units/formula-paper/briefs/`.

Meter, 10 Dec 23:58 UTC: five-hour 20 %, weekly all models 37 %, weekly Fable 47 %.

## Downloads

Published papers and call-for-papers pages only, each named with source and size in the collectors' files before the
fetch, each in its own directory under `C:/Users/User/Documents/projects/research-runs/formula-paper-2026-12-11/`. The
large-job count may fetch missing history of the three public codebases it counts, named with source and size first.

## Progress

- 10 Dec, 23:55 UTC: read; state file, the owner's words, the briefs and the plan file's first version written.
- 10 Dec, 23:59 UTC: wave 1 started (two collectors in the foreground; the stress and the large-job count in the
  background). Both collectors handed back about 4 minutes later: `COLLECT-MODELS.md` (17 texts) and
  `COLLECT-PIPELINES.md` (18 texts), both ending DONE; papers in
  `C:/Users/User/Documents/projects/research-runs/formula-paper-2026-12-11/models/` and `.../pipelines/`.
- 11 Dec, 00:03 UTC: meter 21 % five-hour, 37 % weekly, 47 % Fable; transcripts counted: 7.19 M in all (this session
  4.10 M, collectors 1.01 M and 0.54 M, stress 0.76 M so far, count 0.77 M so far). Analyst started, foreground.
- 11 Dec, 00:13 UTC: the analyst handed back: `POSITION.md` (ends DONE) and `READING-NOTES.md`. Of eleven papers chosen
  it read six in full and one in part; its window limit stopped it before the other four, whose figures it took from
  passages of their own text, marked so. One collector figure was not in its paper's text and is not used.
- 11 Dec, 00:13 UTC: the large-job count handed back unfinished: its selection rule is set (20 jobs a codebase: the 15
  largest whole pull requests and 5 early-history windows; 29 merges of long-lived branches left out by its own
  judgement), and its count runs under nohup, untracked, logs `kit-sandbox/runs2/formula/large/count-<codebase>.log`.
  This session waits on those logs with a background loop (at most 90 minutes), then continues the helper to apply the
  formula and write its tables.
- 11 Dec, 00:20 UTC, checkpoint (the window hook's line: context 281 K of a 309 K hard line). The plan's design is
  set by this session in `units/formula-paper/briefs/C-PLAN-AND-PAGE.md`; a Sonnet writer (kind build) writes the plan
  file and the page from it once `STRESS.md` and the count end with DONE, and finishes the count's tables itself if
  they are not written (so the count helper is not continued). Writing up on Sonnet follows ORCHESTRATION's mistake 10
  (writing-up on the dearest model). Next: wait in the foreground for both files, read the meter in a message of its
  own, start the writer, relay its return. A successor, if one is needed, starts from this line and that brief.

## Hand-over, 11 Dec, about 00:35 UTC (this session is at its window's hard line, about 304 K)

Done: stage A (`POSITION.md`, ends DONE). Stage B in part: `STRESS.md` ends CHECKPOINT, its points 1 to 4 and 6 done
(no nonsense inside the formula's range; faults inside it listed; limits checked against the theorems, three
disagree; the speed-up with the set-up out; where the bottleneck sits; no per-request logs on her branches), point 5
(the rival formulas, left-one-job-out) not run, its section 5 says how to run it; its helper found that the formula as
fitted cannot be tested with a job left out (f3 out leaves its two writing numbers on one run) and that the 1.75 of
`FIT.md` was not computed with the job left out. The large-job count: Black and Hono logs DONE, Vue core running at
00:17; tables not written; `apply.mjs` written, not run. The plan file is its first version only; the page is not made.

For a fresh coordinating session (Opus, kind orchestrate; this file, then `briefs/C-PLAN-AND-PAGE.md`):
1. Read the meter in a message of its own; count this job's transcripts (this session and its subagents) against the
   cap of 30 M; about 20 M were spent by estimate at this line.
2. Start one Opus helper (kind analyse) to run STRESS.md's point 5 as its section 5 describes, put the result in its
   answer section, and end the file with DONE; token limit about 5 M, stop at 35 calls.
3. When that ends, start the Sonnet writer on `briefs/C-PLAN-AND-PAGE.md` (it also finishes the count's tables).
4. Report to the owner with the page's link: the answer first, short.

## Gate refusals met

None yet.
