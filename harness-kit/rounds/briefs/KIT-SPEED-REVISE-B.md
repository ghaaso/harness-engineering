# Brief: kit speed revision, part B (transactions, speculation, restarts, heartbeat) and the hypothesis, 1 December 2026

**Brief of a finished round; some of its premises were later withdrawn; see `research-tree/build/KIT-ARCH-CURRENT.md`, section 3.**

For one helper, kind analyse, Opus, started by the designer session 470516f5 (state file
`research-tree/build/KIT-SPEED-STATE.md`, section "The revision").

token limit 10 M (expected about 8 M, basis hc1-0110)

## 1. The owner's words (they outrank this brief)

Read them in full: `research-tree/build/briefs/KIT-SPEED.md` sections 1 and 7, and
`research-tree/build/briefs/KIT-SPEED-MEASURE.md` section 1. On 1 December, shown the measurements, he answered "Yes,
revise it" to "Revise the speed design with the redo and fork results?", with a cap of 21 M for the revision. Repository
rules: `CLAUDE.md` rules 7, 8 and 9 apply to you directly.

## 2. The frame (read first, in full)

- `docs/program/hypotheses/KIT-SPEED-HYPOTHESIS-2026-12-01.md`: the design as it stands. You own it from now on.
- `research-tree/build/units/kit-speed/MEASUREMENTS.md`: the ten counts and the fork-start run (section 6).
- `research-tree/build/KIT-SPEED-STATE.md`: the pass line, the build order, "What the correction leaves for a
  successor", the fork-start record.
- `research-tree/build/units/kit-speed/check-speed.mjs` and `docs/program/hypotheses/kit-speed-page.html`.

## 3. What you read in full yourself (rule 9)

In `C:\Users\User\Documents\projects\research-runs\kit-algorithm-2026-12-01\text\`: 07-heartbeat, 08-bhg-ch1, 09-zuul,
10-luby (the `.sq.txt` form where there is one, else the `.txt`). Part A reads 01 to 06 at the same time and writes
`research-tree/build/units/kit-speed/revise/PART-A.md`; do not read those sources.

## 4. What you decide (each a new or revised decision block in the hypothesis's form, source and page cited)

1. **Redo, first.** 9.6 % of helpers redone (count 2) puts both list classes under their lines. Design the mechanism
   that bounds redo or its cost on the critical path: what Luby's restarts (10), Zuul's speculative prefixes (09) and
   serializability (08) give, and what the fork result changes (a redone part restarted from the lead's state finishes
   sooner). Put expected redo into the time model.
2. **D63's set rule.** Treating a command that runs code as reading the whole tree makes 83 % of pairs meet (count 1,
   against 2.8 % on files). A finer validation from 08 (and from what the record holds on test selection, c1-0403) that
   stays safe on codebases with no tests or no parser.
3. **D61, the fork.** Fold section 6 of MEASUREMENTS.md: no quicker first write, whole parts sooner, the same or fewer
   tokens from a 0.1 M lead window; untested from a large lead window (count 6 predicts 3.0 M against 1.3 M at the
   lead's median 158 K). Whether 07's promotion gives a stronger start. Revise build piece 5.
4. **The lines and the other counts.** The 4-hour class from 40 jobs (count 7), the hard task's groups (count 3), long
   commands (count 4), the width reached (count 8), the check (count 9): fold each where it moves a term.
5. When part A's file is there (the designer session tells you), fold its decisions in.

## 5. What you change, and the one check

- Revise the hypothesis in place (a new block or a revised one per decision; the build order with verified pieces
  first; the classes that still miss their line named with the reason). Revise `check-speed.mjs` so that it computes
  the lines and predictions from the measured terms including expected redo and the measured fork start. Then run once:
  `node research-tree/build/units/kit-speed/check-speed.mjs` (it runs `tools/check-hypothesis.mjs` and the machine
  checker; up to about 3 minutes, run it in the background and read its output file).
- Update `docs/program/hypotheses/kit-speed-page.html` with the new figures: same look, plain words, no paths or unit
  names on the page, picture first, a handful of numbers. Light and dark both readable at about 1870 px.
- No review, no repair round over small faults, no re-run of unchanged work. Do not commit, stash, reset or switch
  branches (shared checkout). Keep your window small: read each source once, write as you go.
- Hand-back, under twelve lines: what changed per decision, the pass or miss per class, the check's last line, your
  tokens if you can see them.
