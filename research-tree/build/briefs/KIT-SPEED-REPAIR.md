# Brief: kit speed design, repair at two structural causes, 1 December 2026

**Brief of a finished round; some of its premises were later withdrawn; see `research-tree/build/KIT-ARCH-CURRENT.md`, section 3.**

For one helper, kind analyse, Opus, started by the designer session 470516f5 (state file
`research-tree/build/KIT-SPEED-STATE.md`, sections from "The revision" on).

token limit 10 M (expected about 8 M, basis hc1-0110)

Deliverable: the repaired design in `docs/program/hypotheses/KIT-SPEED-HYPOTHESIS-2026-12-01.md`,
`research-tree/build/units/kit-speed/check-speed.mjs` judging every held job, and `docs/program/hypotheses/kit-speed-page.html`.

## 1. The owner's words (they outrank this brief)

His words for the round: `research-tree/build/briefs/KIT-SPEED.md` sections 1 and 7, and
`research-tree/build/briefs/KIT-SPEED-MEASURE.md` section 1. Then, on 1 December, shown that the 40-minute class passed
at its median job, he asked, verbatim: "nigga does the algo only work for specific 40 minte 4 hour like not
generalized??". He was told: the algorithm is general by construction, but tested on each of his 558 held jobs it
reaches the job's own pass line in only a third of the 203 jobs it splits (typical job about nine tenths of its line,
the biggest furthest short), and 14 jobs under 7 minutes are split and come out slightly slower than stock. Two causes
were named: (1) the rule that picks the width ignores the start; (2) the gap is overhead (start, redo, rounds of
parts), the same cause as the 4-hour gap, to be repaired once at that cause, not per size. He answered "Yes, repair
it", with a cap of 12 M. His standing rules: `CLAUDE.md` rules 7, 8 and 9; repairs are structural, never one case
patched at a time, and the algorithm must be general across people and codebases, no promise resting on his own jobs
alone (library: `bash library/lookup.sh structural`).

## 2. The frame (read in full first)

- The hypothesis (D60 to D67, the time model, the pass line, the build order).
- `research-tree/build/units/kit-speed/revise/PART-A.md` (the queue, the list-scheduling bound, redo to the holder).
- `research-tree/build/units/kit-speed/check-speed.mjs` and `per-job.mjs` (the per-job run; its result in
  `per-job.json` and in the state file's section "Every held job, not the class medians").
- `research-tree/build/units/kit-speed/MEASUREMENTS.md` (counts 1 to 10, count 2b, the fork run in section 6).

## 3. What to decide (each a new or revised decision block in the hypothesis's form, with what refutes it)

1. **When to split and how wide.** Replace P = min(p, floor(W/S)) by a rule that weighs the start, redo and the check,
   such that the design is never slower than stock on any job (stock's time W is always available: do not split).
   Say what the rule needs to know at the split, and what of that a session can know then (a measured or estimated W,
   F, p, c; the start's distribution, count 5).
2. **The overhead itself.** Name the field each part of the overhead belongs to and borrow its standard answer whole,
   saying which assumption fails for Claude Code sessions: the start (for example, helpers started while the lead does
   its front, so the start overlaps F; what that costs in tokens; what part of a start can happen before the part is
   named), the tail and rounds (for example, decreasing part sizes at the end, as in loop scheduling with variable
   iteration times; longest first), redo in the last round. The material read this round is in
   `C:\Users\User\Documents\projects\research-runs\kit-algorithm-2026-12-01\text\` (01 to 10); read what you lean on
   in full yourself. Every figure you use comes from the counts; a term that is not counted is named as such and no pass
   rests on it.
3. **The acceptance, per job.** The check judges every held job (count 7's 558) against its own line, not the class
   medians, and reports the share reaching the line, the share faster than stock, and any job slower than stock, overall
   and by job size; keep the class rows as a summary. Fix the pass criterion before you run the repaired model, write
   it in the hypothesis and the state file, and do not change it after seeing the result. Not slower than stock on any
   job is part of it.

## 4. Form, the one check, hand-back

- Revise the hypothesis in place, `check-speed.mjs` (fold `per-job.mjs` into it or call it; keep the machine checker
  and `tools/check-hypothesis.mjs` in it), and the page (same look, plain words, picture first, no paths or unit
  names, a handful of numbers; show the per-job result, for example as the share of jobs reaching their line by size).
- Run `node research-tree/build/units/kit-speed/check-speed.mjs` once at the end, in the background, and read its
  output file. A repair round only if it fails on a breaking fault.
- No review, no re-check of unchanged work. Do not commit, stash, reset or switch branches (shared checkout). Keep your
  window small: read each file once, write as you go.
- Hand-back, under twelve lines: each decision in one line, the per-job result before and after (share reaching the
  line, share faster than stock, jobs slower than stock), the check's last line, your tokens if you can see them.
