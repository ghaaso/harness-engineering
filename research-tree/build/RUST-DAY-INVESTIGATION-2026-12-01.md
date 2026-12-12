# Rust move: why a day and not done (investigation by top 47fc0cb4, 2026-12-01 ~14:00 UTC)

The owner's words: "its getting annoying how we've been at this for a whole day and still aint done investigate this".
Everything below is counted from files; where it is an inference it says so. Times are UTC.

## Where the 24 hours went (2026-11-30 14:00 to 2026-12-01 14:00)
| Span | Hours | What | Source |
|---|---|---|---|
| 14:00 - 18:38 | 4.6 | Setting up: approvals, briefs, the run plan, the base commit | RUST-TOP-STATE.md log; build's first commit 18:38 |
| 18:39 - 20:30 | 1.8 | The port: 39 of the 45 code pieces landed (the last at 23:23) | .harness/landings.jsonl |
| 20:30 - 02:39 | 6.2 | Gates and repairs: 25 repair landings, the first three full runs per level | same |
| 02:39 - 08:12 | 5.5 | Nothing landed. The top had reached its window line; the next top was opened at ~08:10 on his turn (inference: a session cannot start its successor without the owner's turn) | landings gap; state file sections e3838c4f, 1e12e9ae |
| 08:12 - 13:51 | 5.7 | Gates and repairs again: disk full 09:30 (25 min stopped), last full runs, the owner page 11:45, his approval, the round of the seven items | same |

Landings in all: 86 passed, 22 failed their check and were undone, 7 conflicts (6 of them on the one shared targets.json).

## Tokens (research-tree/build/tools/count-session.mjs: input + cache creation + cache read + output, once per message id)
18 coordinating sessions (5fad4d6f to 47fc0cb4): 710 M in all; coordinators 274 M (39 %), their helpers 436 M.
The cap recorded for the flat tree is 224 M (r58-0036, r58-0041, r58-0053). Without the first three sessions: 610 M.
A coordinator lived about 100 calls (20 to 45 minutes) at 140 to 200 K per call. Weekly meter 0 % -> 25 %.
Not checked: how earlier tops counted against the cap; helpers of helpers.

## Why it does not finish
1. The checks met a real build only at the gates. A full run of a level takes about 45 minutes (l1-gate-4: 2761 s) and every
   page check shares lane 1, so the levels take turns (l2-gate-4 waited 40 min). The runs found faults in the checks and in
   the run set-up: ports in use, nothing installed, a log looked for in the copy, scans counting every line, a 500,000-byte
   cap with no source. The round of the seven items made 22 ids hold with no change to the program.
2. The finish line (PLAN.md: a level is done when run.mjs --level n exits 0) cannot be reached as written. At level 2, 15 ids
   fail: FM-06.loop and FM-27.count record what helpers did during the move (one went on after a refusal; 91 cargo build
   runs) and no work undoes that; FM-09.grep counts the hook starting the JS checks; C-048/049 need Windows Sandbox; C-004
   (with FM-01.picture and FM-09.nonode through it), C-021, C-025, C-027 were left after two repair rounds (rule 8); C-042,
   and C-013, C-043 ("did not run", no answer from the page driver) were never triaged ("not asked for"); C-047 e is one
   comment word.
3. Coordination: 18 tops in 24 hours, each filling its window with helpers' reports; one hand-over waited 5.5 hours.
4. Two slips of 47fc0cb4: placeholder lines in a row's "tests" undid a landing (fixed, landed 13:50); the row re-ran only
   two ids at level 1 although the levels share the check bodies (re-run started 13:52).

## What is left in the program (level 2), by cause
Five differences on the screen: one label overlap in 1 of 24 samples; 3 things of today not on show in 68 states; 6 arrows in
the air where the data allows 4; the page 1071 px high against 1004; a new helper not on the picture within 60 s.
Two checks that never ran (the page driver got no answer). One comment word in the glue script.

## The way out (reasoned, for his word where a floor or rule 8 is touched)
- He looks at the Rust tool itself: it is installed (C:/rust-work/install-test-l2-fix-layout/session-tool.exe). No record in
  the state file that he has seen it run.
- One finishing round: the five screen differences and the three un-triaged checks, each a row with before/after pictures.
  Rule 8 stopped these at two rounds, so a third needs his word.
- Accepted exceptions: a short list, each id with his record, read by run.mjs, so a level can pass while the checks about
  the move's own history stay visible. A floor change (FM-02): his word.
- One coordinator on a large window to the end; helpers' reports to files, a line each to the coordinator.

## Added 14:00 UTC: level 1 after the re-run
The 14 other changed ids at level 1: 9 hold, 5 fail (FM-06.loop, FM-09.grep, FM-09.nonode, FM-14.load, FM-27.count).
Levels now: 89 of 102, 84 of 99, 48 of 59. FM-14.load is level 1's own: it has no baseline value for C-041.
