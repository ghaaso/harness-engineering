# Brief: the formula's job-side inputs counted on large jobs (stage B, part 2)

Kind run, Sonnet. Deliverable: `research-tree/build/units/formula-paper/COUNT-LARGE.md`.
token limit 3 M (expected about 1.4 M, basis hc1-0110)
Stop at 40 tool calls, whatever is left. You cannot see your own tokens: the calls are your limit. Write the output's
heading and your selection rule first; its last line `DONE` written last.

The owner's words: `research-tree/build/units/formula-paper/OWNER-WORDS.md`. Read it first; it outranks this brief. Only
jobs that take a plain agent session an hour or more matter to him.

## What for

A formula for a coding pipeline's speed-up against a plain session
(`docs/program/hypotheses/KIT-SPEEDUP-FORMULA-HYPOTHESIS-2026-12-11.md`; read sections 2, 3 and 7 only) was applied to
900 counted changes in three codebases (Black, Hono, Vue core): median 6 places, 2.1 % with 100 places or more. By the
formula's own session rates (a start of 150 s, then 1.5 to 10 s a place) a job of an hour has about 350 to 2,300 places.
Count, with the same programs, the formula's inputs on jobs that large.

## The programs (they ran on the 900; do not change what they count)

In `C:/Users/User/Documents/projects/kit-sandbox`: the count's driver and its parts in `scripts/v2/` (how to run them:
`scripts/v2/HANDBACK-driver.md`, `runs2/READY-driver.md`); their records `runs2/<codebase>/records.jsonl`; the reach of
tests, `scripts/v2/formula/reach.mjs` (output `runs2/formula/reach.json`); the formula applied,
`scripts/v2/formula/apply900.mjs`. What the count is and its rules: `research-tree/build/units/kit-positions/COUNT.md`
(its first section and its rules only). New programs and outputs go in `scripts/v2/formula/large/` and
`runs2/formula/large/`: copy, do not edit the existing ones.

## Do

1. Set the selection rule before counting, the same for all three codebases, and write it at the top of the output:
   a. Whole pull requests. In these codebases most pull requests land as one squashed commit on the default branch (a
      merge commit, if any, is taken against its first parent). On the default branch's first-parent history, size
      every change cheaply (`git diff --numstat` against its parent: lines added and deleted in source files, leaving
      out tests, docs, lock files, generated and vendored files as the count's own rules do). Take the 15 largest per
      codebase. Leave out changes that only reformat, move or rename; say how you tell, and list what you left out.
   b. Early history. From the first commit at which the codebase holds at least 1,000 lines of source, consecutive
      windows of first-parent commits, each window closing when it has changed at least 3,000 source lines; the first
      5 windows per codebase; each window is one job, from its first commit's parent to its last commit.
2. Count each selected job with the count's programs (places, pieces, chain depth; the reading apply900 uses), and the
   reach of its tests by the method of reach.mjs.
3. Apply the formula as apply900.mjs does (its settings; the session at 4.2 and 7 s a place; check time by test name and
   by file; 4 and 50 lanes; 4 and 16 slots), and give for each job the session's own time by a + b n and whether it
   reaches an hour.
4. Write COUNT-LARGE.md: the rule; per codebase a table of the jobs (change id, lines, places, pieces, depth, check
   seconds a place, session minutes, the formula's speed-up at each setting); their distribution beside the 900's; how
   many reach an hour; what could not be counted and why.

## Rules

Machine time only; no model is called. If counting all jobs will take more than 4 minutes, run it in the background with
a log whose last line is a done line, write into the output what is running and where, and hand back saying so: you will
be continued by a message when it ends. Do not poll. Each shell call under 240 s. Run as many indexers at once as the
driver did for the 900, never more. If a clone is shallow or lacks history, write the fetch needed (source, and the size
the host publishes for that repository) into the output first; then fetch only the missing history of that public
codebase into its existing clone. No other download or install. No commit. Write only the output file and the two
sandbox directories above.

Return in under 12 lines.
