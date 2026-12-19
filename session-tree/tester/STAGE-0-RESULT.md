# Session tree tester, stage 0: the result (2026-12-11)

Written by session b724b70d, the third coordinator of stage 0 (after cc6a87db and 70ac3e6d). The plan:
`docs/program/hypotheses/CONTEXT-TREE-TESTER-HYPOTHESIS-2026-12-11.md` (passed, r58-1019, not edited). His words:
`research-tree/build/briefs/CTREE-TESTER-STAGE-0-2026-12-11.md`, "His words"; they outrank this file.

## The answer

The tester is built and works end to end: copying a session works, a copy reads the donor's cache, all four futures
ran, the judge scored every step, no check was dropped on either job, no set-up fault and no leak in the shake-down.
**One thing must change before stage 1: job one is too short.** Its window grew 6.6 K a feature against the plan's
basis of about 30 K a step; projected over the job, the donor ends near 171 K and Opus never compacts, where the plan
needs about two compactions (D4 point 4, D6 point 1). The refutation clauses of D4 and D6 are met: the job is resized
before stage 1 is asked for. Priced again for a resized job, stage 1 comes to about 0.38 to 0.65 B counted tokens
(central 0.52 B) against the plan's 0.6 B: not over half above it, so cost does not send the design back. Nothing here
compares the futures; the shake-down decides nothing about the tree (D2 point 4).

## 1. What was built, and where (all under `research-tree/build/ctree-tester/`)

| part | where | built by | state |
|---|---|---|---|
| runner: donor a step at a time, copies at step boundaries, the four futures, manifest, usage of every call, resume after a stop | `runner/` (`BUILT.md`) | R, Opus | live test on Haiku, then the shake-down |
| judge: programs only, outside every clone, leak scan of transcripts | `judge/` | G, Opus | self-tests 124 (job one) and 403 (job two) judgements, all held |
| job one (a small library written for the test; 3 foundation steps, 18 features in 3 sets, three orders, about ten rules, one replaced in F3) | `jobs/job1/` | J1, Sonnet | proved |
| job two (mustache.js 4.2.0, MIT, 113,734 bytes; his yes 03:40) | `jobs/job2/` | J2, Sonnet | proved |
| *fresh*: her tree at 2a64d2fb by `git archive`, with the three repairs of D1 point 2 (i), run in image `d2-embed-gpu:4` | `fresh/` (`BUILT.md`, `RUNNER-CALLS.md`) | FR, Opus (his "Yes, build it here", 04:00) | her suite runs; replay clean |
| analysis (shake-down counts; campaign test, first and final look) | `analysis/` | A, Sonnet | self-test 40 of 40 |
| protocol | `PROTOCOL.md` | A | version 1 frozen 05:13, sha256 e5b13658... |
| departures list | `DEPARTURES.md` | A, then each unit | 40 lines, all before the shake-down |
| probes | `probes/PROBES-2.md` | P2, Sonnet | six of six ran |
| proving | `proving/PROVING-job1.md`, `proving/PROVING-job2.md` | V1, V2, Sonnet | below |
| shake-down counts and pricing | `shakedown/COUNTS.md`, `shakedown/PRICE-STAGE-1.md`, `shakedown/price-stage1.mjs` | this session | below |

Run folder (outside every repository): `C:/ctt-runs/stage0/` (records `runs/sd1/`, judge results `judge/sd1/`, console
`sd1-console.log`).

## 2. Proving (D7 point 1, D5 point 3)

- Job one: 82 of 82 checks kept: each passes on the reference solution and fails on its changed version. None dropped.
- Job two: 361 checks over the three orders, none dropped; 403 judgements (21 reference states, 361 changed versions,
  the rest report and transcript cases), 0 expectations not met, 0 set-up faults, 0 leak hits.
- Ruled here, by D7 point 1: the changed version of `A3.others` (job two) also fails six earlier "works" checks when the
  judge re-runs them as "breaks nothing". D7 point 1 asks that the check pass on the reference and fail on its changed
  version; it does both, and each of the six earlier checks has its own changed version that proves it. The check is
  **kept**, the changed version unchanged; the extra fails are the "breaks nothing" kind seeing a change that breaks
  earlier behaviour.
- Replay of the reference solution's acts through each future's set-up: job one 0 refusals in 690 hook events; job two
  0 refusals in 693 hook events (231 an order), 708 acts covered by the permission set, none outside it.
- Found while proving, to repair before stage 1: her gate refuses a filing whose entry names no place on the map (steps
  A6 and C6 of job two add only `bin/` and a test); the runner's entry for such a step must name a place the map knows.
  A changed repository needs an honest report (done by files in job two; the judge could rebuild it).

## 3. Probes against the plan's assumptions

| assumption (plan) | shown |
|---|---|
| a copy of a headless session at a turn boundary starts with the donor's window and leaves the donor's transcript unchanged (D3) | yes: new id, the donor's window, donor untouched; in the shake-down the donor's transcript was unchanged after every copy |
| a copy can be made to compact before its next call (D5) | yes, by `/compact` and by `--autocompact` on a fork; `--autocompact` accepts only 100,000 and above (a departure line) |
| a copy's first call reads the donor's cache (D13) | yes: in the shake-down the summary copies' first calls were 96 % and 97 % cache reads, 54 to 293 s after the donor's last call; fresh and empty read the shared prefix (19 K) |
| his Opus setting (compaction window 400,000) applies to one process (D6) | **not shown**: no process ran near 400 K; every result line reports a window of 1,000,000. The first resized donor shows it or not. |

## 4. The shake-down (donor sd1, job one, order ABC, Opus; 05:13 to 05:32)

Six steps F1 to A3 on *stay*; at A3 two *summary*, two *fresh*, one *empty* copies; an entries copy after each step.
11 step lines, all judged; 73 model calls; 3.4 M counted tokens (0.7 M of them the entries copies); 17 minutes of steps.

- D4, growth and calls a step: F1 8 calls, window 25 to 35 K; F2 5 calls, +12 K; features A1 to A3 3 calls and
  5 to 8 K each (mean 6.6 K). Window after A3: 73 K. **Below the target; see the answer.**
- D6, fill at the point: 68 K at A3, the first of six points; 0 summaries behind.
- D13, a copy's first call: summary copies 96 to 97 % cache read; one fresh copy wrote 12 K of cache, the other none.
- D2, defects by kind (counts, one donor; no reading): *stay* 0 of 6 steps failed any kind; *summary* 0 of 2; *fresh*
  failed the "current" check (the rule replaced in F3: it used the old commit wording) in 2 of 2; *empty* failed
  "rules" and "report" in 1 of 1. "works" and "breaks nothing" were never failed by any future: the plan's flag that the
  checks may be too easy, at a fill of 68 K, stands open until a resized donor reaches its limit. The instrument check
  (D5 point 6): *empty* failed the rules where *stay* did not, once.
- *fresh*'s "current" fails are not a set-up fault: by D5 *fresh* is given the opening instructions (which hold the
  old rule) and the tree's packet; the replacement was said only in F3's prompt, so only the tree's store could carry
  it. That is the kind of loss the test is built to see, and with one donor it is read as nothing.
- D10, set-up faults: 0 (no repeated attempt, no stop, no unjudged step, no message id in two groups). Leak hits: 0.

## 5. Set-up faults met during stage 0

- The command-line program was not logged in when started from a shell: the first probe round ran nothing; he logged it
  in at 03:45.
- `--autocompact` refuses values under 100,000.
- A clone made with the machine's line-ending setting wrote 170 wrong reports in job two's repair; deleted and redone.
- Her gate refuses an entry with no place on the map (A6, C6 of job two): to repair in the runner's entry before stage 1.
- None in the shake-down itself.

## 6. Departures

`DEPARTURES.md`, 40 lines, each written before the run it bears on (auto memory off in every trial process; standing
rules in the opening prompt only; `--autocompact` floor; the permission set; the repaired tree and its image; the order
of futures at a point; and the rest). None added by this session.

## 7. Stage 1 priced again (D13 point 2)

From `shakedown/PRICE-STAGE-1.md` (counted tokens; one donor, six steps; estimates):

| calls a step at the resized size | per donor | six donors | against the plan (96 M, 0.6 B) |
|---|---|---|---|
| 8 (as F1, a 35 K step, took) | 63 M | 0.38 B | 66 % |
| 12 (the plan's figure) | 86 M | 0.52 B | 90 % |
| 16 (the features' rate) | 109 M | 0.65 B | 113 % |

Resized job assumed at 35 K a step (two compactions in 21 steps). Measured inputs: 31 K window after a compaction,
1.65 K output a call, a 6 K summary, extra calls of each copy over *stay* (summary 3, fresh 3, empty 7), entries
copies 2 calls at the fill after every step (9.2 M a donor, not in the plan's figure). About 2 to 4 hours a donor at
14 s a call. At the meter's weights roughly a sixth (the shake-down's calls were 94 % cache reads). Not more than half
above the estimate in any row: the design is not sent back on cost. It is sent back on size (D4, D6).

## 8. Tokens used by stage 0 (counted from the transcripts, once per message id)

| who | M |
|---|---|
| cc6a87db (coordinator) | 12.3 |
| its helpers (P, J1, J2, F, A) | 23.0 |
| 70ac3e6d (coordinator) | 14.5 |
| its helpers (P2, G, FR, R, V1, V2) | 38.4 |
| b724b70d (this session) | about 4 (3.1 counted at 05:53; the page, records and commit after) |
| trial sessions: probes 2.2, shake-down 3.2, runner tests on Haiku 1.3 | 6.7 |
| **stage 0** | **about 99** |

Cap 100 M (raised from 75 M by him). Above the brief's estimate of 50 M: the coordinators' windows and the Opus builds
of the runner, the judge and the *fresh* repair. The plan's session (ccfa6728) is not counted here.

## 9. What is not tested

Job two's growth a step (no shake-down on it); orders BCA and CAB in a live run; points after A3; a window near 368 K
and whether his compaction setting applies; *fresh* past six steps of store; any model but Opus; Git Bash running her
hook on a live session beyond these six steps.

## Next (each waits for his word)

Resize both jobs to the plan's target (about 35 K a step) and prove the new checks; repair the runner's entry for steps
with no place on the map; then one resized donor to its first compaction, which also shows his compaction setting; then
ask stage 1 with its cap from those figures.

DONE
