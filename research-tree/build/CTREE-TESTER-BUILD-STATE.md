# Session tree tester, stage 0: build state

Session cc6a87db
Session 70ac3e6d (from 03:47, the hand-over; token limit of this session and its helpers 60 M)
Session b724b70d (from 05:48, the hand-over from 70ac3e6d; token limit of this session and its helpers 25 M)
Cap 100 M tokens (raised by the owner, "Yes, 100 M", about 04:25)
Started by the owner: 2026-12-11 03:33 (+05:00), the time this session began work (the start of the session is his word
for stage 0 and its cap).
Brief: `research-tree/build/briefs/CTREE-TESTER-STAGE-0-2026-12-11.md` (his words in it outrank it and the plan).
Plan (passed, r58-1019, never edited): `docs/program/hypotheses/CONTEXT-TREE-TESTER-HYPOTHESIS-2026-12-11.md`.
Deliverable: `research-tree/build/ctree-tester/STAGE-0-RESULT.md`
Run folder (outside every repository): `C:\ctt-runs\stage0\` (trial clones, transcripts copies, judge results, logs).

## Read in full by this session (Order, point 1)

The plan (all of it); `research-tree/build/CTREE-TESTER-STATE.md` (the 39 mistakes); `docs/program/learning/MECHANISMS-TRIALS.md`;
`harness-kit/ORCHESTRATION.md`; `CLAUDE.md`; `library/INDEX.md`; `research-tree/build/ENFORCEMENT-TABLE.md`.
Not yet read at their places: both designs, the pipeline, both audit parts (read where a unit's choice leans on them).

## Platform facts found (not yet probed)

- The command-line program is not on the path. The one this app runs: `C:\Users\User\AppData\Local\Claude-Data\claude_pzs8sxrjxfjjc\claude-code\2.1.337\898e4a1935ae\claude.exe`, version 2.1.337.
  Flags present: `-p`, `--resume <id>`, `--fork-session`, `--session-id`, `--autocompact <tokens>`, `--settings`,
  `--setting-sources`, `--model`, `--effort`, `--output-format json|stream-json`, `--permission-mode`, `--bare`,
  `--no-session-persistence`, `--append-system-prompt`.
- His user settings: `modelSettings.claude-opus-5-5.autoCompactWindow = 400000` (Opus compacts near 368 K); no hooks,
  no user CLAUDE.md.
- Containers: `node:24-bookworm-slim` and `python:3.12-slim` are already on the machine: checks can run with the network
  off and nothing downloaded.
- The teammate's tree at 2a64d2fb, `research-tree/build/ctree/`: 124 files, 1.04 MB, Python (lookup, maps, store,
  window). Python is not on this PC's path: her hook in a trial session needs a Python the host can run, or a wrapper
  into the container. To settle in unit F.

## Design of the instrument (the decisions this session took to carry out the plan; each derived, none asked)

1. **Futures run one after another at the same path.** A copy resumes a transcript that names the donor's absolute
   paths; a copy at another path could write into the donor's clone. So at a copy point the work folder is
   snapshotted, each future runs in the same folder after a restore, the donor (*stay*) goes last from the same
   snapshot. Costs wall time, not tokens.
2. **Auto memory off in every trial process** (one `--settings` file for all). With it on, a future could read what an
   earlier future wrote (same folder, same memory folder). Departure from "as his sessions run": listed.
3. **No CLAUDE.md in a job's repository.** The standing rules are in the opening prompt only (plan D4 point 3).
4. **Leak check.** Trial sessions can in principle read any path on the disk. The judge scans every trial transcript
   for any path or file name of the judge, jobs' checks, references or changed versions; a hit is reported.
5. **Summary future**: by the platform's compaction on the forked copy, before the step: `/compact` sent in print mode
   or `--autocompact <small>` on the fork, whichever the probe shows working (plan D5 names the setting; `/compact` is
   the same compaction invoked directly: a departure line if used).

## Priced plan of units

Bases: Opus build unit 8 M (limit 22.5 M) and Sonnet build unit 3.0 M (1.8 to 3.7 M; limit 6.6 M) are the lean
units of the model build, as the tree's build plan quotes them (section 3); Sonnet run 1.55 M (limit 2.3 M) and read
2.05 M (limit 2.7 M), r57-0188; a coordinator call about 0.24 M, r57-0173. Trial sessions: priced from the plan's
per-call figures (D13), an estimate until the shake-down counts them.

| unit | kind, model | output | expected M | limit M | waits on |
|---|---|---|---|---|---|
| P probes | test, Sonnet; probe sessions Opus | `ctree-tester/probes/PROBES.md` | 2.5 | 4 | nothing |
| J1 job one | build, Sonnet | `ctree-tester/jobs/job1/` | 5 | 8 | nothing |
| F read her tree for *fresh* | read, Sonnet | `ctree-tester/fresh/READING.md` | 2 | 2.7 | nothing |
| R runner | build-invariant, Opus | `ctree-tester/runner/` | 8 | 16 | P |
| G judge | build-invariant, Opus | `ctree-tester/judge/` | 8 | 14 | J1's format (INTERFACES.md) |
| A analysis, protocol, departures | build, Sonnet | `ctree-tester/analysis/`, `PROTOCOL.md` | 3 | 6.6 | INTERFACES.md |
| V prove checks, replay through set-ups | run, Sonnet | `ctree-tester/proving/` | 3 | 4.6 | J1, G |
| J2 job two (outside library) | build, Sonnet | `ctree-tester/jobs/job2/` | 5 | 8 | his yes to the library |
| S shake-down | the runner, 6 steps on Opus, one set of copies | run folder; counts by A | 11 | 16 | R, G, V |
| this session | orchestrate, Opus | state, result, page | 20 | | |
| **sum** | | | **67.5** | | |

Under the cap of 75 M. Above the brief's 50 M because the coordinator's window is priced at its measured call cost and
the shake-down at the plan's per-call figures. If he says the repair of *fresh* is built here (an Opus unit, 8 M),
the sum passes 75 M: that is asked as "cap:" then. Waves: 1 = P, J1, F, A (none is built round copying); 2 = R, G
after P; 3 = V; 4 = S. The meter is read before each wave.

## Questions due to him

- GIVEN (his answer "Yes, fetch it", 2026-12-11 03:40): the outside library for job two: mustache.js 4.2.0, MIT, no dependencies, from the npm registry
  (`https://registry.npmjs.org/mustache/-/mustache-4.2.0.tgz`), 113,734 bytes unpacked. Why: plain JavaScript, so the
  checks run in the node container already here; one file of logic, small enough that 21 steps grow it; no
  dependency to fetch.
- Who builds the repair to what a fresh window is given: after unit F, with the short list below.

## Repair list for *fresh* (D1 point 2 (i)), from her code

From unit F's reading (`ctree-tester/fresh/READING.md`, file:line at 2a64d2fb):
1. (a) Opening instructions: not carried; the packet is the whole prompt (window/relay.py:31, 48). Repair: carry them in
   the packet (about 10-15 lines in window/packet.py), or the runner puts them in front of the packet (none of her lines).
2. (b) No judge input: the packet puts the done-test into each item's next step (packet.py:93-95); store/feed.py:105-128
   runs pytest at each place commit and sets witnesses. Repair: drop those lines; a witness-off switch in feed.py and
   place.py (about 4 lines each); freeze the set points.
3. (c) No claim true only of the old window: the header "The last window reached its line; this packet replaces it"
   (packet.py:128-129) and the note's wording (133, 135). Repair: reword; the note optional (about 5 lines).
4. Running it: her code needs Linux (fcntl), git, tree-sitter and filefind; her image ctree-counts:1 is not on this PC
   (built for aarch64). An image holding these must be found or built: an install, his word needed. Filing is refused
   unless a commit subject matches her boundary pattern (core.py:54): to be configured.
About 20 lines of code and 30 of tests in all (an estimate). Not yet asked who builds it.

## Departures list

Kept at `ctree-tester/DEPARTURES.md` (unit A writes it from the lines above and below; every line before the run it
bears on).

## Log

- 03:33 started; Order point 1 read; meter 5-hour 3 %, weekly 33 %, Fable 43 %; window 190 K at 03:50.
- before 03:40 wave 1 started: P (probes), J1 (job one), F (reading her tree), A (analysis, protocol, departures).
- Commit 5189ef45: the plan's six files, unchanged (the plan's sha256 equals its pass file's). The commit check refused
  the first try (no committed record names them; r58-1019 is in a journal line staged by session ccfa6728, not mine):
  committed with a "No record:" line saying so. The hypothesis gate refused one command that combined a `sed -i` on the
  scratch message with the commit; split into two commands, the commit passed.
- He approved mustache.js 4.2.0 for job two ("Yes, fetch it"). J2 starts next.
- P blocked: the program started from a shell says "Not logged in"; no probe ran (probes/PROBES.md). Found without a
  model call: --autocompact accepts only auto or 100000 and above. Asked him to log the program in; he asked for the
  command in chat; given.
- F done (fresh/READING.md); repair list above. J2 started after his yes. J1, J2, A running.
- Window about 225 K here: the hand-over line is near.
- 03:45 he logged the program in ("Done, logged in"); `claude auth status`: loggedIn true, claude.ai, max. Meter at 03:45:
  5-hour 5 %, weekly 34 %, Fable 43 %. Window of cc6a87db 230 K: hand-over.

## Hand-over (from cc6a87db to the next coordinator, 2026-12-11 03:46)

Read first: the stage 0 brief (his words outrank it), this file, `ctree-tester/INTERFACES.md`, the plan's D3, D5, D6, D7,
D10, D12, D13 and section 7, `ctree-tester/probes/PROBES.md`, `ctree-tester/fresh/READING.md`.

Still running, started by cc6a87db (they report to it, not to you; watch their files, start no duplicate):
- J1 job one: `ctree-tester/jobs/job1/BUILT.md` ends in DONE when finished (limit 8 M).
- J2 job two on mustache.js 4.2.0: `ctree-tester/jobs/job2/BUILT.md` (limit 8 M).
- A analysis, PROTOCOL.md, DEPARTURES.md: `ctree-tester/analysis/BUILT.md` (limit 6.6 M).
Wait on them with a background until-loop on the DONE line, never by polling in the foreground.

Next, in order:
1. Rerun unit P (probes) now that the program is logged in: the six probes as `probes/PROBES.md` lists them, set up
   in `C:/ctt-runs/probe/` (run.sh logs each call). Note: `--autocompact` accepts only auto or 100000 and above.
   Nothing is built round copying before P shows it works; if it fails, D3's fallbacks in order, and report.
2. Ask him who builds the repair of *fresh* (the list above, "Repair list"), as one "approve:" question; and, if the
   repair goes ahead, the image her code needs (an install: name it with source and size).
3. Wave 2 after P: R runner (build-invariant, Opus) and G judge (build-invariant, Opus), from INTERFACES.md and the
   design points of this file; then V (run, Sonnet) proves every check of both jobs and replays the reference acts
   through each future's set-up; then S, the shake-down (job one, six steps, one set of copies, Opus), with
   *stay*, *summary*, *empty* (and *fresh* only if its repair is built; else three futures, said so, D13 point 4).
   Freeze PROTOCOL.md (its sha256 and time) and add every departure before the run.
4. A prints the shake-down counts; price stage 1 again (D13 point 2); write STAGE-0-RESULT.md (the brief's last
   section; last line DONE); records through `node tools/journal.mjs`; one private page for him; commit own files by
   explicit path; no push.
Tokens so far: count from the transcripts (this session cc6a87db and its helpers under
`C:/Users/User/.claude/projects/C--Users-User-Documents-projects-harness-engineering/cc6a87db-797d-42d2-bd32-2bf35e492c0f/`), once per message id.

## Session 70ac3e6d (coordinator from 03:47)

- 03:50 counted (tools: `ctree-tester/tools/count-tokens.mjs`, once per message id): cc6a87db 7.63 M, its five helpers
  5.42 M (J1 and J2 still running), this session 1.2 M: stage 0 so far about 14.3 M of the 75 M cap. Meter 03:50: 5-hour 5 %,
  weekly 34 %, Fable 43 %. `claude auth status`: loggedIn true.
- Wave 2a, started 03:52: P2 probes rerun (run, Sonnet, limit 4 M, output `probes/PROBES-2.md`); G judge (build-invariant,
  Opus, limit 14 M, output `judge/`). G does not rest on copying, so it starts beside P; R waits on P.
- 04:00 asked him (approve:) who builds the repair of *fresh*, with the offline import test of the d2-embed-gpu:4 image.
  His answer: "Yes, build it here". Unit FR starts: build-invariant, Opus, limit 14 M, output `fresh/` (a copy of her code at
  2a64d2fb taken by `git archive`, repaired; her branch untouched). If stage 0 then heads past 75 M, "cap:" is asked when due.

Cap 100 M tokens (raised from 75 M by the owner, 2026-12-11 about 04:25, to "cap: ... Raise the stage 0 cap from 75 M to 100 M?": "Yes, 100 M")
- 04:00 to 04:27: P2 done (`probes/PROBES-2.md`: copies work, first call reads the donor's cache, `/compact` and `--autocompact`
  on a fork both compact, permissions and auto memory settled; DEPARTURES 16 to 19). FR done (`fresh/BUILT.md`: three repairs,
  image d2-embed-gpu:4 runs her suite, five runner calls; DEPARTURES 24 to 33). G done (`judge/BUILT.md`: self-test 124
  judgements on job one; DEPARTURES 20 to 23). J1 done 04:04 (cc6a87db's helper). J2 still running (cc6a87db's helper).
- 04:27 meter: 5-hour 16 %, weekly 36 %, Fable 46 %. Window of 70ac3e6d 203 K.
- Wave 3, 04:28: R runner (build-invariant, Opus, limit 16 M, `runner/`); V1 repair and prove job one's checks, replay the
  reference acts through each future's set-up (build, Sonnet, limit 6.6 M, `proving/PROVING-job1.md`). Job two's proving (V2)
  after J2's DONE.

## Hand-over (from 70ac3e6d, written 04:30 while wave 3 runs; brought up to date at the hand-over itself)

Read first: the brief (his words outrank it), this file, `ctree-tester/INTERFACES.md`, `DEPARTURES.md` (lines 1 to 33),
`probes/PROBES-2.md`, `judge/BUILT.md`, `fresh/BUILT.md` and `fresh/RUNNER-CALLS.md`, then `runner/BUILT.md` and
`proving/PROVING-job1.md` when they end in DONE. His answers today: fresh repair built here ("Yes, build it here", 04:00);
cap raised to 100 M ("Yes, 100 M", about 04:25). Tokens: `node ctree-tester/tools/count-tokens.mjs <transcripts>`, once per
message id; stage 0 is cc6a87db and 70ac3e6d with their helpers (the fan-out gate also counts ccfa6728, the plan's session,
because this file names it: about 11 M more than the stage's own count).

Running (helpers of 70ac3e6d; watch their files, start no duplicate): R runner (`runner/BUILT.md`), V1 job one's checks
repaired and proved, the replay through each future's set-up (`proving/PROVING-job1.md`). Of cc6a87db: J2 job two
(`jobs/job2/BUILT.md`).

Next, in order:
1. Commit the landed parts by explicit path (probes, judge, fresh, analysis, jobs, runner, proving, INTERFACES, DEPARTURES,
   PROTOCOL, tools, this file); no push. Add the runner's and V1's proposed departure lines to DEPARTURES.md (from 34).
   INTERFACES.md: add the judge's extra fields (judge/BUILT.md, proposal 1) and `points` keyed by order.
2. When J2 ends in DONE: V2, the same as V1 for job two (repair `_lib/run.mjs` exiting 2 on any exception: a session's code
   that throws must be a fail, exit 1), build, Sonnet, limit 6.6 M.
3. Freeze PROTOCOL.md (sha256 and time in this file), then the shake-down: the runner's shake-down mode (job one, ABC, F1 to
   A3, copies before A3, all four futures), on Opus, started as a background command; keep the PC awake.
4. `node analysis/analyse.mjs --mode shakedown` prints the counts (D2, D3, D4, D5, D6, D13); price stage 1 again (D13
   point 2) from the measured growth per step, calls per step and a copy's first call; write STAGE-0-RESULT.md (the brief's
   last section, DONE last); records by `node tools/journal.mjs` (dry run, then --append); one private page for him (answer
   first, a handful of numbers, plain words, no paths or ids); commit own files; no push.
- 04:35 note from the plan's session (local_c42e43fe): a lapsed cache costs at the meter's weights; order at a point changed (DEPARTURES 34), sent to R; first calls carry seconds since the donor's last call.
- 04:42 J2 done (jobs/job2/BUILT.md: 361 checks over three orders, none dropped). V2 started: job two's checks repaired and proved, the replay (build, Sonnet, limit 6.6 M, proving/PROVING-job2.md).
- 05:00 R done (runner/BUILT.md; live test on Haiku 1.34 M). Toy donors moved out of runs/ and judge/ to C:/ctt-runs/stage0/toy/records/ so the shake-down's analysis reads only the shake-down. DEPARTURES 35 to 40 from the runner. Waiting on V1 before the shake-down (it uses job one's checks).
- 05:13 V1 done (proving/PROVING-job1.md: 82 of 82 kept; judge self-test 124 of 124; replay: 0 refusals in 690 hook events, none possible by permissions). PROTOCOL.md version 1 frozen for the shake-down: sha256 e5b13658557f277edec5561c9ae64a8a9a0d5b1626c5eb26e0a2c12cd8376373 at 2026-12-11 05:13 +0500. Meter 05:14: 5-hour 22 %, weekly 37 %, Fable 47 %. Window 70ac3e6d 231 K.
- 05:15 shake-down started: donor sd1, `node runner/ctt-run.mjs shakedown --donor sd1` (all four futures), log C:/ctt-runs/stage0/sd1-console.log.

## Hand-over update (70ac3e6d, 05:20; supersedes "Running" and "Next" of the hand-over above)

Done and committed (75a115c9, d97be711): probes, judge, fresh, runner, analysis, protocol v1 (frozen), departures 1 to 40,
job one with its proving. Not committed yet: jobs/job2 (V2 is editing it).

Running:
- The shake-down, donor sd1: a background command of 70ac3e6d, `node research-tree/build/ctree-tester/runner/ctt-run.mjs
  shakedown --donor sd1`, console `C:/ctt-runs/stage0/sd1-console.log`, records `C:/ctt-runs/stage0/runs/sd1/`, judge
  results `C:/ctt-runs/stage0/judge/sd1/`. If it stops with exit 4 or 5 (a fault of D10's list), the same command resumes
  from the same point; both attempts stay in the log. It is finished when steps.jsonl holds F1 to A3 for *stay* and the six
  copies at A3 (2 summary, 2 fresh, 1 empty) and the console shows the runner's end.
- V2 (helper of 70ac3e6d): job two's checks repaired and proved, the replay: `proving/PROVING-job2.md` ends in DONE.

Next, in order:
1. When V2 is DONE: commit jobs/job2 and proving/PROVING-job2.md by explicit path.
2. When the shake-down ends: `node research-tree/build/ctree-tester/analysis/analyse.mjs --root C:/ctt-runs/stage0 --mode
   shakedown --out research-tree/build/ctree-tester/shakedown/COUNTS.md` (check its options in analysis/BUILT.md). The
   analysis does not count the entries copies (future `entries` in calls.jsonl): count them with tools/count-tokens.mjs on
   the transcripts or from calls.jsonl, and add them to the cost. Read: growth per step and calls per step (D4: is a step
   20 to 30 K?), the fill at the point (D6), a copy's first call cache read against creation and `since_donor_last_call_s`
   (D13: the cache life), the defect share by kind in each future (D2: neither zero nor one), set-up faults (D10: over one
   in ten means repair first), leak hits.
3. Price stage 1 again (D13 point 2): counted and at the meter's weights, from the measured growth, calls per step, the
   compaction calls, a copy's first call, the entries copies; set beside the plan's 0.6 B (96 M a donor). Over half above
   the estimate: the design is looked at again first (D13 point 2), fewer points before fewer donors.
4. STAGE-0-RESULT.md (the brief's last section; DONE last); records by `node tools/journal.mjs` (dry run, then --append);
   one private page (answer first, a handful of numbers, plain words, no paths or ids); commit own files; no push.
- 05:32 the shake-down sd1 ended, exit 0, about 32 minutes: 11 step lines (stay F1 to A3, summary x2, fresh x2, empty x1 at A3), all judged, 0 set-up faults; the entries copy at the last boundary filed 21, 0 not; donor transcript unchanged. Next is step 2 of the hand-over update (the analysis).
- 05:40 V2 done (proving/PROVING-job2.md: none dropped; judge self-test 403 judgements, 0 failed expectations; replay 0 refusals). Open for the successor: mutant A3.others also fails 6 earlier works checks when the judge re-runs them as 'breaks nothing' (it changes earlier code, which is what that kind sees); decide by D7 point 1 and write it in the result. Job two and its proving committed.

## Session b724b70d (coordinator from 05:48)

- 05:48 found the shake-down ended (exit 0, 05:13 to 05:32) and V2 done. Ran the analysis (`ctree-tester/shakedown/COUNTS.md`)
  and the pricing (`shakedown/price-stage1.mjs` -> `PRICE-STAGE-1.md`). Ruled A3.others of job two kept (D7 point 1).
- Finding: job one grows 6.6 K a feature; a donor would end near 171 K with no compaction: D4 and D6 refuted as built; the
  jobs are resized before stage 1. Stage 1 priced for resized jobs: 0.38 to 0.65 B (plan 0.6 B).
- Tokens counted at 05:53: cc6a87db 12.3 + helpers 23.0, 70ac3e6d 14.5 + helpers 38.4, trial sessions 6.7, this session 3.1:
  about 98 M; about 99 M with the page. No helper started by this session (the cap left no room).
- STAGE-0-RESULT.md written (DONE); records r58-0121 to r58-0123; one private page for him. Stage 0 is finished.
- 06:00 page for him published (private): https://claude.ai/artifact/63Xczr5U2yfapjTLgoDxSK. Stage 0 closed; nothing running.

## The next piece: resize, repair, one donor to its first compaction (priced 2026-12-11, b724b70d)

His "go" (typed in session ccfa6728, relayed by it; it answered a report that named this piece; no size named). Priced
from stage 0's counted figures before anything is spent; nothing started until he answers "cap:".
- Resize both jobs to about 35 K a step by real work (D4, D6) and prove the new checks: measured stage 0 units, job one
  J1 5.6 + V1 8.2 = 13.8 M, job two J2 13.4 + V2 9.9 = 23.3 M: about 37 M.
- The runner's entry for steps with no place on the map (build-invariant, Opus, small): about 3 M.
- One resized donor, job one, to its first compaction (about 10 steps at 35 K), entries copies each step, one set of
  copies at A6: 25 / 33 / 41 M at 8 / 12 / 16 calls a step (the model of shakedown/price-stage1.mjs).
- This coordinator: about 6 M.
- Expected about 80 M; asked cap 100 M (jobs at 1.25x, 16 calls a step, coordinator 8 M).
