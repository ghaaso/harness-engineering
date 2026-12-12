Session 4630c627
Cap 19 M tokens (raised from 12 M by the owner's "Start the run" in this session, 2026-12-01)

App id local_f6f6590d. Brief: `research-tree/build/briefs/KIT-SPEED-MEASURE.md` (its section 1, the owner's words, outranks it).

## Log

- 2026-12-01: usage read twice before any start (weekly all models 20 %, Fable 12 %, resets 2026-12-07).
- Counts: `research-tree/build/units/kit-speed/measure/` (extract.mjs over 5,270 threads, 10.4 GB; ten count scripts;
  outputs in `measure/out/`). One correction round before the final figures: active time counted as time-split
  does (a background wait is not work), exact-description redo, an all-readable subset for groups, brief length
  linked. No review.
- Fork-start run: prepared in `C:/Users/User/Documents/projects/research-runs/kit-speed-fork-2026-12-01` (two copies,
  six briefs, README); lead state read into this session. The six starts were refused: the app refuses
  `start_session` on a turn begun by another session's task; the tier hook refuses the fork arm without a model,
  and the fork option takes none. The subagent fork is off (`CLAUDE_CODE_FORK_SUBAGENT=0`). No app file, flag or
  setting was touched.

## Hand-back

Results: `research-tree/build/units/kit-speed/MEASUREMENTS.md` (sections 0 and 2 hold the table with n, median,
p90, the decision fed and the direction).

| # | count | result | moves |
|---|---|---|---|
| 1 | overlap of concurrent helpers (D63) | 2.8 % of 4,230 pairs meet on files (6.6 % with searches); 83 % if running code reads all | down, as D63 is written |
| 2 | redo | 9.6 % of 914 helpers (strict); expected gain 1.39 (40-min, line 1.52), 4.51 (4-hour, line 5.12) | down |
| 3 | a hard task's groups (D62) | groups >= P in 80 % of 79 code jobs (81 % of 16 fully readable) | up |
| 4 | long commands (D65) | 5,950 over 60 s; 66 % foreground (median 144 s) | up |
| 5 | fresh start (D61 baseline) | 208 s, 1.19 M, 17 calls (1,955 helpers) | none |
| 6 | tokens per call | per call = window; lead window at a start 158 K (p90 454 K); a fork with the same calls 3.0 M against 1.3 M | down for fork tokens |
| 7 | 4-hour class over all threads | 40 jobs (was 10): line 5.22, predicted 6.80 | firmer |
| 8 | width reached | median 1 at once, p90 4; 2 jobs at 20 | none |
| 9 | the check | single test 1.0 s, full run 3.1 s (p90 28 s, 58 s) | none |
| 10 | errors, compactions | errors 2.5 % of calls; compaction 101 s, 0.4-0.7 an active hour | small |

Not measured: the fork start (D61), because its starts were refused; refusals at the 20 limit (the error text is
not in the cache); whether a redo fell on the critical path; the sets of shell commands (only flagged).

Tokens, once per message id from this session's transcript: 6.75 M at 39 messages before the hand-back (no
helpers, no sessions started). Cap 12 M. The fork run would add about 5 to 7 M, because each fork re-reads this
session's window (about 0.33 M) on every call.

STOPPED: the fork-start run needs the owner's word in this session (the app starts sessions only on his own words
here) and a cap above 12 M; everything else is done; nothing committed.

## Fork-start run (after the owner's "Start the run", 2026-12-01)

- Meter before the starts: weekly all models 21 %, Fable 13 %; this session's window 102 K.
- Original parts (same helpers, from the cache): A collect 109 s, 8 calls, 0.23 M (first write 97 s, 0.17 M);
  B build 89 s, 9 calls, 0.25 M (first write 49 s, 0.12 M); C read 177 s, 10 calls, 0.65 M (first write 149 s, 0.48 M).
- Limits per start: fresh 1.5 M (expected about 0.4 M), fork 3 M (expected about 1.2 M: about 10 calls on a 0.1 M window).
- The A briefs had no copy line: the start prompts add it (the output would otherwise land in this checkout).
- Started: A and B in both arms at once; C refused at first (the app's "5 of them working at once"), started after.

## Hand-back of the fork-start run

| part | fresh: first output write s / whole s / tokens | fork: first output write s / whole s / tokens | right? |
|---|---|---|---|
| A collect | 132 / 149 / 1.45 M | 99 / 115 / 1.32 M | both yes |
| B build | 66 / 144 / 1.29 M | 47 / 93 / 1.30 M | both yes |
| C read | 94 / 430 / 3.17 M | 126 / 165 / 1.36 M | fork 78 parts, fresh 148, past 106 |

A fork read the lead's 0.1 M window from the cache and needed fewer calls: the same or fewer tokens per part, no faster
first write (median +19 s), quicker whole parts (median 34 s). Full table: MEASUREMENTS.md section 6.
Not measured: repeats per arm, a fork from a large lead window, a forked helper.
Tokens, once per message id: the six sessions 9.89 M, this session 12.93 M, in all 22.8 M: past the 19 M cap by 3.8 M
(this session's own spend was counted low when the limits were set; C fresh passed its 1.5 M limit). Nothing committed.
DONE
