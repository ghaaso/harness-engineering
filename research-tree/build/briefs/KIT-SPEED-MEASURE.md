# Brief: every measurement the kit speed design needs (1 December 2026)

**Brief of a finished round; some of its premises were later withdrawn; see `research-tree/build/KIT-ARCH-CURRENT.md`, section 3.**

For one session (kind run, Sonnet), started on the owner's word (section 1). State file:
`research-tree/build/KIT-SPEED-MEASURE-STATE.md` (create it; first act: the line `Session <first 8 characters of your
session id>` alone on a line, then `Cap 12 M tokens`). Output: `research-tree/build/units/kit-speed/MEASUREMENTS.md`
and the scripts under `research-tree/build/units/kit-speed/measure/`.

## 1. The owner's words (verbatim; they outrank this brief)

To "approve: measure the forked helper start (about 6 M tokens)?" he answered "Approve". Then, when asked how it could
be measured before anything is built, he was told it tests a feature Claude Code already ships. Then:

"Okay, yeah, I give approval to start a new session, subsession, child session, whatever the fuck. Also, Claude Code
limits up till 20 sessions from what I've seen. All the limits of Claude Code, as far as I've seen, uh, since it's a
local app, everything is in the directory. Like we can actually manually go down and bypass shit like turning flags
true, false type shit. I've done that before, and it's not illegal either. So we can actually go that route as well.
Okay, like there's no problem in that. So take that into consideration as well, and like yeah, you can start the
session. Also, make all the measurements that could even be remotely relevant to this, so that would help us out later.
Or the helper you've set up, help it out so that it can exploit as much benefit as possible."

His earlier words for this round: `research-tree/build/briefs/KIT-SPEED.md` sections 1 and 7.

## 2. What to read (only this)

- `docs/program/hypotheses/KIT-SPEED-HYPOTHESIS-2026-12-01.md`: what each decision (D60 to D66) marks `count first`.
- `research-tree/build/KIT-SPEED-STATE.md`: the line per class, the build order, the approve: record.
- `research-tree/build/units/kit-speed/time-split.mjs`: how transcripts are read (reuse its parsing; the root is
  `C:/Users/User/.claude/projects`, helpers under `<session>/subagents/`).
- `harness-kit/ORCHESTRATION.md` section 3 (a limit line per helper, the meter before a start).

## 3. The run he approved (at most 6 M tokens of the 12 M)

The fork start, by heartbeat's protocol (07 p9): the same part started as a fresh helper and as a forked helper, on
the same model, from the same lead state, in a copy of this repository (not the shared checkout). Record per start:
seconds and tokens (input + cache creation + cache read + output, once per message id) to the first file write;
number of calls; cache-read share; and whether the part was finished correctly when the helper is let run (a small
part, so this costs little). Pick three past list jobs of this repository whose parts are written in its transcripts;
at least three starts per arm, as many as fit in 6 M. Both arms at the same level: both subagents (the Agent tool with
the fork subagent type, against a fresh subagent) or both sessions (start_session with context "fork" against
"fresh"). This session's environment showed `CLAUDE_CODE_FORK_SUBAGENT=0`; check first which level works, and say so.
Do not edit the app's files, flags or settings for this: it needs a handful of starts at once, far below the 20-session
limit, and the session-level fork already exists. Turning flags on is an option recorded for the build, with the owner's
word then.

## 4. The counts (from held transcripts and repositories, no run, no model)

One script per count; each row of MEASUREMENTS.md says what was counted, n, median and p90, which decision it feeds,
and whether the figure moves that decision's prediction up or down (the designer revises the hypothesis, not you).
1. **Overlap (D63, the redo risk).** Helpers that ran at the same time in one job: the share of pairs whose write set
   meets the other's read or write set (files from Read, Grep, Glob, Edit, Write calls; shell writes noted as unseen).
2. **Redo (the largest risk).** Files a helper wrote that another thread edited again in the same job; helpers whose
   work was redone or thrown away (a later helper given the same file or task).
3. **A hard task's groups (D62).** Jobs that wrote 5 or more files, in this repository and the product repositories
   held on disk: group the written files by their static imports; the number of separate groups against the width P.
4. **Long commands (D65).** Shell commands over 60 s: how many already ran in the background; time from the start to
   the session's next call that used the result.
5. **The start (D61 baseline).** Per helper: time and tokens to the first write, by model, by brief length, by kind.
6. **Tokens per call against context size**, main sessions and helpers: what a forked helper starting at the lead's
   window will pay per call (the token line).
7. **The 4-hour class (the line's weakest row, 10 jobs).** W, F, files and test time again with the job's active time
   counted over all its threads, to enlarge the sample; the line per class recomputed the way `check-speed.mjs` does.
8. **Width actually reached:** the most helpers at once per job, and any wait or refusal at the 20 limit.
9. **The check (c).** Test commands per project: single tests against full runs, their times.
10. Anything else a transcript shows that changes a term of the time model (W, F, p, c, the start, redo). Add it
    and say why.

## 5. Tokens, form, hand-back

- Cap 12 M for this session and its helpers (expected about 9 M: the run up to 6 M, basis a fresh helper's 1.26 M
  before its first write, KIT-RESEARCH-STATE; the counts about 3 M, basis hc1-0110, run on Sonnet 1.4 M). A fresh
  usage reading before starting the run's helpers, and a limit line in each helper's brief.
- No review, no repair round, no re-run of unchanged work. Commands over 2 minutes in the background. Do not commit,
  stash, reset or switch branches (shared checkout).
- Hand-back, in the state file: the table of results, tokens once per message id, what was not measured and why, last
  `DONE` or `STOPPED: <why>`. To the starting session, under twelve lines: the fork start against the fresh start, and
  which counts move the predictions.
