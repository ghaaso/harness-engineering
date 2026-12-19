# Brief, common part: the kit speed-first round, 1 December 2026

**Brief of a finished round; some of its premises were later withdrawn; see `research-tree/build/KIT-ARCH-CURRENT.md`, section 3.**

Read by helpers A, B and C of the designer session 470516f5 (state file `research-tree/build/KIT-SPEED-STATE.md`).

## 1. The owner's words (they outrank every brief of this round)

His words for the whole kit speed work: `research-tree/build/briefs/KIT-SPEED.md` sections 1 and 7. For this round,
verbatim, on 1 December 2026 after the repair failed its rule on tokens and on reach: "I think we should ignore the token
cost, do proper performance engineering here, maximizing as much throughput and speed as possible, and using various
methods, algorithms, all of that shit, all of that stuff, etc., etc. And we'll look at how to decrease token usage after
where we have a very good, we have the amazing results on throughput and speed, etc., etc." His cap for the round: 25 M.
His standing rules: `CLAUDE.md` rules 7, 8 and 9 (no design questions to him; the deliverable first; mechanisms first,
the material read in full by the session that designs, no sweeps over forms to find a design); repairs are structural,
never one case patched at a time; the algorithm must hold across people and codebases, not only his jobs
(`bash library/lookup.sh structural`); the comparison is stock Claude Code as shipped, running the job as one session.

## 2. What is fixed before you start

- **The pass criterion**: `KIT-SPEED-STATE.md`, section "The speed-first pass criterion". Not to be changed. Tokens are
  not judged in this round; time is. A term that is not counted takes its least favourable value in the pass run.
- **The frame** (read the parts you lean on, once): the hypothesis `docs/program/hypotheses/KIT-SPEED-HYPOTHESIS-2026-12-01.md`
  (the time model; D60 to D70: the queue, longest piece first, redo to the holder, D68's online width rule, D69's
  overhead and take-back, D70 the per-job acceptance); `research-tree/build/units/kit-speed/MEASUREMENTS.md` (counts 1
  to 10, count 2b, section 6 the fork run: a fork holding the lead's context wrote first no sooner, 99 s against 94 s);
  `research-tree/build/units/kit-speed/repair/CHECKPOINT.md` (the facts counted: a piece's time median 98 s, spread
  factor 4.2 across jobs, not knowable at the split; count 5's start over 1,955 writing helpers: median 208, mean 311,
  p10 37, p25 104, p75 400, p90 661 s); `research-tree/build/units/kit-speed/check-speed.mjs` (the simulation of D68 and
  D69, the per-job judging; `per-job-repair.json` its result: 47 % of split jobs reach their line, 1 slower than stock).
- **Held data for any count** (no run, no model): the transcript cache
  `C:/Users/User/AppData/Local/Temp/claude/29140a92c6ee6732/470516f5-1823-4f2e-957e-5d572f7649cb/scratchpad/kit-speed-cache`,
  read through `research-tree/build/units/kit-speed/measure/lib.mjs` (environment `KIT_CACHE=<that folder>`; see
  `measure/count2b-redo-size.mjs` for the pattern). A count is allowed where a decision would otherwise rest on an
  uncounted term; write it as `measure/count11-*.mjs` (A) or `measure/count12-*.mjs` (B), output under `measure/out/`,
  and append a short section to MEASUREMENTS.md.
- **Limits of the machine and the app** (from the record): at most 20 helpers at once in a session, helpers of helpers
  counted (observed, library t7 records); the check lane here has 4 slots (r57-0159); memory 31 GB. The kit is for other
  machines too: say what holds only here.

## 3. Form of each decision (in your own output file, not the hypothesis)

Decision; alternatives, each with strengths and weaknesses for our use (Claude Code sessions on a codebase); why the
choice follows, by a chain of reasoning from the mechanism and the counts; what it rests on (counted, quoted from a paper
you read in full, or uncounted and so taken at its least favourable value); what would refute it. Name the field each
mechanism comes from and the assumption that fails for model sessions. Then a **simulation spec**: the exact event rules,
parameters with their source, and which variant is the pass run and which are printed beside it. Write as you go: your
file is your checkpoint if you reach your window line (about 233 K).

## 4. Not yours

Do not edit the hypothesis, `check-speed.mjs` or the page (helper C does). No review, no re-check of unchanged work.
Do not commit, stash, reset or switch branches (shared checkout). Hand-back under ten lines: each decision in one line,
any count's result, what is uncounted, your tokens if you can see them.
