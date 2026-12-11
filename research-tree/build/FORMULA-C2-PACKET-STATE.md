# State: the C2 packet of the formula paper (plain-session runs on hour-long jobs, run by the teammate)

Session 4628fdce

Cap 10 M tokens

Kind orchestrate, Opus. Started 11 December 2026, 09:51 UTC, from the brief
`research-tree/build/units/formula-paper/briefs/C2-PACKET.md`; the owner's words quoted in it outrank it. The cap is his
("Yes, 10 M cap", 11 December 2026) and counts this session from its first message plus its helpers, as the fan-out
gate counts.

Deliverable: `research-tree/build/units/formula-paper/c2-packet/`, the packet the teammate is sent (the eight jobs with
URL, base commit, request text, judging tests and fetch command; the order of the twelve runs; the logging; the run
protocol; the "Before C2" predictions to be sealed; where she pushes; what she settles herself), with
`research-tree/build/FORMULA-PAPER-PLAN.md` and the owner's page revised (C1 out; what C1 was to give comes from C2 and
from C4 and C6; C2's packet prepared). Done when the packet's files end DONE, the plan and the page say so, and the seal
has been put to him as an "approve:" question. No run of the jobs, no install, no push; the one commit is the seal, on
his yes.

## Plan and prices (tokens)

| wave | helper | kind, model | brief (in `units/formula-paper/briefs/`) | output | expected | limit | stop at |
|---|---|---|---|---|---|---|---|
| 1 | jobs | run, Sonnet | C2-1-JOBS.md | selection by a fixed rule, the twelve-run order, the formula's figures, the job folders | 2.2 M | 3.5 M | 70 calls |
| 1 | protocol | build, Sonnet | C2-2-PROTOCOL.md | PROTOCOL, LOGGING, the snapshot and token tools, each checked once | 0.9 M | 1.5 M | 40 calls |
| 2 | predictions | build, Sonnet | C2-3-PREDICTIONS.md | PREDICTIONS (to seal), README, the plan revised | 1.0 M | 1.8 M | 40 calls |
| 2 | page | build, Sonnet, general-purpose (Artifact tool) | C2-4-PAGE.md | the owner's page in place | 0.7 M | 1.3 M | 25 calls |
| all | this session | orchestrate, Opus | | briefs, one check, the seal question, the report | about 3.5 M | | |

Expected about 8.3 M of the 10 M. The jobs helper's figure is two of the large-job count's helper (1.01 M, counted in
the repair stage) for choosing and then describing; the others from r57-0173 (a Sonnet reader, runner or builder in the
build, 0.4 to 1.1 M). This session's figure: about 0.2 M a message at its present window. Wave 2 starts only if the
spent tokens plus its limits stay under the cap.

## Decisions taken here (from the record; written into the briefs)

- Tests given: each job's working copy is its base with the end commit's tests laid over it, because "finished means
  the repository's and the job's tests pass" (the plan, section 4) is decidable only if the tests are in the tree. So
  the session writes the places outside test files (n_s), and fewer of the 57 jobs reach an hour than COUNT-LARGE's 9
  (which counted test places too); unions of two or three consecutive early-history windows are added as candidates so
  that eight hour-long jobs (at 7 s a place, the plan's rule) can be found.
- Kinds by a fixed line-share rule on the diff (moved or copied, new files, edits in existing files): an assumption,
  since D179 defines the kinds only by example.
- The working copy holds no later history (a fresh repository from the base tree), web tools are denied, and the
  request says to work from the repository alone: the reference solution must not be reachable.
- Run order: the two longest first (b over an hour, last third against first third); the second run of the first job
  third, so that the plan's stop at a factor 1.8 is tested early.
- Snapshots of the working tree every 60 s into a separate ref, so that the thirds can be measured even where the
  session changes files by shell commands.

## Progress

- 09:51 UTC: started; read the board, the brief, CLAUDE.md, ORCHESTRATION.md, the repair stage's state ("After the
  report"), the plan (sections 1 to 7), COUNT-LARGE, OWNER-WORDS and REPAIR's answer. This file written first.
- 09:53 UTC meter: weekly all models 43 %, Fable 51 %. 10:07 UTC meter: 45 %, Fable 54 %. Four briefs written.
- 10:08 UTC: wave 1 started (jobs, protocol; foreground). This session's window is near its line (hook: 239 K of
  280 K): from here only starts, one check and the seal question. If it stops, a successor continues from this file:
  wave 2 = briefs C2-3-PREDICTIONS.md and C2-4-PAGE.md (meter read first, a message before); then check PREDICTIONS.md,
  put in its SHA-256 (README), ask "approve: commit the sealed predictions file ..." and commit only that file on yes.
- About 10:17 UTC: wave 1 back. Jobs helper (38 calls; 126 K by its own report, counted later from transcripts): the
  eight are hono-w1-3, black-w2-4, core-w2-4 (unions, counted whole, 69 to 78 min at 7 s), core-pr09, black-pr11,
  hono-w5, black-pr01, hono-pr02 (51 to 59.8 min at 7 s, flagged; all eight over an hour at 10 s); kinds 3 need thought,
  3 linked, 2 like; codebases 3, 3, 2. Run order 1 hono-w1-3, 2 core-w2-4, 3 hono-w1-3 again, 4 black-w2-4, 5 core-pr09,
  6 black-pr11, 7 hono-w5, 8 black-pr01, 9 hono-pr02, 10 core-w2-4, 11 black-w2-4, 12 black-pr01. Formula-v2 at 50/16
  by name, b 4.2/7/10: only Hono reaches 1 (hono-pr02 1.91 at 10 s); Black 0.11 to 0.42; Vue core 0.19 to 0.61. Open
  and hers: Node version of core-w2-4, Python for Black 2018-19, pytest for Black's result file; core-pr09 has no test
  file of its own (judged by the existing tests). Protocol helper (10 calls): PROTOCOL, LOGGING, both tools, both checks
  passed. Next: wave 2.
- 10:19 UTC meter 46 %, Fable 56 %; wave 2 started and back: PREDICTIONS.md (P1 to P5, measures fixed, limits),
  README.md (its SHA-256 line), the plan revised (C1 out; C2 packet prepared); the page republished (version 4; one
  Edge screenshot at 1870 px). Check: every packet file ends DONE; the file's SHA-256 equals README's
  (14676fed2adb907275682e53de3b68c6a24916764b3ca5637c4c10b7635dcf87); no name to ask in what she is sent.
- The owner answered "Yes, commit it" to the seal question; the predictions file committed alone on his line, not
  pushed. Tokens: about 5.7 M of the 10 M by the creep gate's count before the seal (this session and its helpers).
- Left for after the runs: known-failing lists come from her reference runs; the other ten unions keep summed counts.
