# Brief C: fold, build and run the speed-first design (kit speed-first round, 1 December 2026)

**Brief of a finished round; some of its premises were later withdrawn; see `research-tree/build/KIT-ARCH-CURRENT.md`, section 3.**

One helper, kind analyse, Opus, started after A and B hand back. Read `research-tree/build/briefs/KIT-SPEED-FAST-COMMON.md`
first; it holds the owner's words, which outrank this brief, and the fixed criterion.

token limit 8 M (expected about 6 M, basis hc1-0110)

Deliverable: the speed-first design in the hypothesis, `check-speed.mjs` judging it on all 558 jobs, and the page.

## Do

1. Read `research-tree/build/units/kit-speed/fast/A-TAIL.md` and `fast/B-PATH.md` (the decisions and their simulation
   specs). Where they meet (copies, take-back, idle sessions), follow the rule each states for the meeting; if they
   contradict, take the one whose ground is counted, and say so.
2. The hypothesis: the hypothesis gate needs `docs/program/learning/MECHANISMS-NEURAL.md` and `MECHANISMS-DATA.md`
   read in full by you first. Add the decisions as D71 onward in its form; the criterion copied from the state file;
   D68's token line marked as set aside for this round (the owner's words); Limits; the reading ledger. Its reference
   check: never write a capital N or D, a space, then digits.
3. `check-speed.mjs`: keep the machine checker, `tools/check-hypothesis.mjs` and the "before" (D68, D69) rerun under
   the drawn start; add the speed-first design per the specs; per job, the criterion's lines as PASS/FAIL and the score
   (T_lim/T median and p10, W/T by size); each method's share (the design with that method off); tokens (paid session
   time over W) by size, reported only. Write `per-job-fast.json`. Exit 1 if the criterion fails.
4. Run it once in the background, read the output, append the result to the state file.
5. The page `docs/program/hypotheses/kit-speed-page.html`: same look, plain words, picture first: the speed-up over
   stock by job length, before and after, and what each method buys; a handful of numbers; no paths or unit names.
6. A repair round only for a breaking fault in your own build. Hand-back under twelve lines.
