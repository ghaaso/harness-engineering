# Brief: kit speed revision, part A (scheduling theory), 1 December 2026

**Brief of a finished round; some of its premises were later withdrawn; see `research-tree/build/KIT-ARCH-CURRENT.md`, section 3.**

For one helper, kind analyse, Opus, started by the designer session 470516f5 (state file
`research-tree/build/KIT-SPEED-STATE.md`, section "The revision").

token limit 8 M (expected about 6 M, basis hc1-0110)

## 1. The owner's words (they outrank this brief)

Read them in full: `research-tree/build/briefs/KIT-SPEED.md` sections 1 and 7, and
`research-tree/build/briefs/KIT-SPEED-MEASURE.md` section 1. On 1 December, shown the measurements, he answered "Yes,
revise it" to "Revise the speed design with the redo and fork results?", with a cap of 21 M for the revision. Repository
rules: `CLAUDE.md` rules 7, 8 and 9 apply to you directly.

## 2. The frame (read first, in full)

- `docs/program/hypotheses/KIT-SPEED-HYPOTHESIS-2026-12-01.md`: the design as it stands (D60 to D66, the time model
  T_kit = F + start + (W - F)/P + c, the pass line per class).
- `research-tree/build/units/kit-speed/MEASUREMENTS.md`: the ten counts and the fork-start run (section 6).
- `research-tree/build/KIT-SPEED-STATE.md` sections "The pass line per class" and "What the correction leaves for a
  successor".

## 3. What you read in full yourself (rule 9: no helper summaries, no skimming)

In `C:\Users\User\Documents\projects\research-runs\kit-algorithm-2026-12-01\text\`: 01-greedy, 02-approx, 03-online,
04-sgall, 06-schwiegelshohn (the `.sq.txt` form where there is one, else the `.txt`). 05 (Graham) and 07 to 10 are read
by part B; do not read them.

## 4. What your part decides

Answer each with a decision block in the hypothesis's own form (the choice; the alternatives with their strengths and
weaknesses for our use: Claude Code sessions on a developer's job, part sizes unknown at the split, about one helper in
ten redone; why the choice follows; what would refute it), citing source and page:

1. Unknown part sizes. D60 assumes equal parts. Do the non-clairvoyant on-line bounds (03, 04) change the pass line or
   the width rule for jobs whose part sizes are not known at the split? Give the bound that applies and what it does to
   the line formula in `research-tree/build/units/kit-speed/check-speed.mjs`.
2. Order. Does LPT or another list order (02, 06) shorten the span over the unequal groups that count 3 found (D62)?
   What it needs to know in advance, and what of that a session can know.
3. Redo from the scheduling side. Redo of 9.6 % of helpers puts both list classes under their lines (count 2). What do
   01 to 06 give on jobs that fail and are re-run (re-execution, restarts, preemption, slack in the width): a bound on
   the span under redo, and a rule that keeps the schedule inside its line. Part B covers Luby (10), Zuul (09) and
   transactions (08); keep to what your sources give.
4. Anything else in 01 to 06 that changes a term of the time model (W, F, P, c, the start, redo). Say why.

## 5. Output, form, hand-back

- Write `research-tree/build/units/kit-speed/revise/PART-A.md`, at most about 14 KB: the decision blocks, then a short
  reading ledger, one line per source: what its mechanism can and cannot do for us, with the counterexample (rule 9; no
  leaderboard figures, a published gain is never a reason).
- Do not edit the hypothesis, check-speed or the page: part B owns them and folds your file in.
- No review, no repair round, no re-check of unchanged work. Do not commit, stash, reset or switch branches (shared
  checkout). Keep your window small: read each source once, write as you go.
- Hand-back, under ten lines: each decision in one line, what it moves (the line, the prediction, a decision number),
  and your tokens if you can see them.
