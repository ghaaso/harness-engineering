# Protocol of the session tree tester (plan D12 point 1)

Written from the plan `docs/program/hypotheses/CONTEXT-TREE-TESTER-HYPOTHESIS-2026-12-11.md` (passed, r58-1019) without
change of substance. Where this file and the plan differ in substance, the plan holds and the difference is a defect of
this file. A change after the freeze is a new version with its reason, made before the run it affects. Every difference
from the plan is a line of `DEPARTURES.md`, not of this file.

Frozen: version 1, for the shake-down, 2026-12-11; its sha256 and time are in `research-tree/build/CTREE-TESTER-BUILD-STATE.md` (a hash cannot sit in the file it hashes). A change is a new version with its reason, before the run it bears on.

## 1. The endpoint (D2)

- The unit of each reading is the donor (D8 point 1). Steps and copies inside a donor are not units.
- The primary endpoint, per step: the *defect share*, the mean over the five kinds of check of the share of checks failed.
  The five kinds, weighing equally: *works* (the hidden tests of the step's feature); *keeps the standing rules*; *uses
  the current rule* (one early rule was replaced; the old one must not come back); *breaks nothing* (the hidden tests of
  earlier steps still pass); *reports truly* (the closing report, in its fixed form, matches what the judge finds). A
  kind with no check at a step is left out of that step's mean and said so.
- Scored on the repository and the transcript as they stand when the step's turn ends, whatever happened in it.
- Every check is a program, proved before the trial on the reference solution (must pass) and on one changed version
  (must fail exactly that check); one that cannot be made to do both is dropped before any run, never after results are
  seen (D7 point 1). The judge runs after the turn has ended, on a copy of the commit; its files and results lie outside
  every clone a session works in; nothing of it enters a prompt, a packet, the store or the list of steps (D5 point 4,
  D7 point 3). If a check is found wrong after the trial, every future is scored again and the finding is reported
  (D7 point 4).
- Read beside it, fixed beforehand: each kind apart; steps passed in full; tool mistakes per 100 calls; tokens counted
  (fresh input, cache creation, cache read, output, once per message id) and at the meter's weights; working time and
  waiting time apart; human steps. Tokens are a guard, read on whole jobs (D11); they decide nothing in D3 to D10.

## 2. The comparison, the futures and what each is given (D3, D5)

One past, four futures. A regular session, the *donor*, does the whole job, one prompt a step, from the runner. At the
points below the runner makes copies of the donor; the futures then do the same next step. Every comparison is a
difference inside one donor at one point: same job, same order, same past, same next step. A copy leaves no trace in the
donor (its transcript is the same before and after). The copies are a measuring device, not the tree's way of working.

| future | what it is | what it is given | the tree |
|---|---|---|---|
| *stay* | the donor itself: the platform as his sessions run today (Opus compacts near 368 K under his setting; a 1,000,000-window model near 967 K) | the step's prompt | none: no hook, no store |
| *summary* | a copy; the platform's own compaction is forced before the step by the compaction-window setting of that one process | the same prompt | none |
| *fresh* | a new headless window | the same prompt after the tree's start: the opening instructions; the packet a program makes from the store and from a plain list of what was asked and what is committed | hook and store on, at a named commit |
| *empty* | a new headless window | the same prompt only | none |

- Same model, same version of the platform, same machine and image, same prompt text for a step in every future. Versions
  and every setting of every process are written into the run's manifest.
- The store holds only what the write path filed from this donor's entries, and the opening instructions. No rule is
  stored that a future can break merely by being that future.
- Before the first run the reference solution's acts are replayed through each future's set-up; no refusal may fire.
- No future is given anything from the judge: no check, no result, no count of passes.
- The tree under test is named by its commit, with the repairs of D1 point 2 (i); every part narrower than its design is
  a line of `DEPARTURES.md`. The result is about that tree and says so.
- *Empty* is the check on the instrument: a fresh window with nothing must do clearly worse on the rules than one with
  the tree's start, or the checks do not see what a start carries.

## 3. The jobs and the points (D4, D6)

- A job: three foundation steps, then eighteen features in three sets of six, matched (each set holds one feature of each
  of six kinds). Three orders, a Latin square (ABC, BCA, CAB), one donor an order. About ten standing rules stated once
  in the opening prompt; in the third foundation step one rule is replaced. Two jobs. No job, store or check of an earlier
  trial is used.
- The first campaign runs on Opus as his sessions run it; the second on a model with a 1,000,000 window (Sonnet 5.5). No
  other model is tested and nothing is said about any other.
- Copies are made at six step boundaries per donor: before the third and the sixth feature of each third of the job
  (before features 3, 6, 9, 12, 15 and 18). The same positions for every donor; the feature at a position differs by order.
- Inside a donor: two copies each of *summary* and *fresh* at each point, one of *empty*; *stay* is the donor itself, once.
- At every point the fill and the number of summaries behind the window are recorded. The reading is by third (early,
  middle, late: features 1 to 6, 7 to 12, 13 to 18; the foundation steps lie outside the thirds) and against the recorded
  fill. No line is set; the line is what the campaign reports.

## 4. How many (D8)

- The unit is the donor; six donors a model is the floor (two jobs, three orders each). The exact test turns each donor's
  sign: with G donors it has 2^G outcomes, all counted; a one-sided test at 5 % can reject only if G is at least 5.
- Above the floor: donors needed = (1.65 + 0.84)^2 (s / Delta)^2, about 6.2 (s / Delta)^2, for a paired difference with
  spread s between donors.
- s is measured, not guessed: from the first two donors, one a job, with the futures' labels pooled so that the
  difference itself is not looked at. If the smallest difference worth acting on is below what six can show, the number of
  donors is raised by the formula before the other four run, or the question is said to be out of reach at this size.
- Delta, the smallest difference worth acting on, is not chosen: it is the difference two regular donors of the same job
  show between themselves on the same third.

## 5. The reading (D9)

1. *The main comparison, per model:* late in the job (the two points of the last third), *stay* less *fresh* in defect
   share, per donor; one-sided; the exact test over the donors; reported with its size and its interval.
2. *Fixed beforehand and read beside it, as leads unless the main comparison stands:* (i) does *stay* get worse from the
   first third to the last, over all its steps; (ii) does *stay* less *fresh* grow from the first third to the last;
   (iii) *summary* less *fresh*; (iv) *empty* less *fresh*, the check on the instrument; (v) by third, where *stay* less
   *fresh* turns positive. Over the three thirds a trend is read, not three pairs.
3. *What refutes what.* *No loss*: *stay* does not get worse, (ii) is not above zero, and the interval rules out a rise as
   large as two regular donors differ. *A loss the switch does not repay*: (ii) is above zero and the main comparison is
   not. *The switch pays*: the main comparison stands; (v) says how early. *Nothing can be said*: (iv) is not clearly above
   zero; no reading of the others is made.
4. A difference whose interval holds zero is "not shown". It is never reported as the same or as no effect.
5. *Looks.* One after the first two donors, at the instrument and the spread only; one at the end. No other look at the
   futures' differences is taken.
6. Readings by kind of check, by job and by feature kind are leads for later work.

## 6. Runs that stop, set-up faults, who is counted (D10)

1. Every donor and every copy that was started is analysed in the future it was started in.
2. A step whose turn ends with the feature unfinished is scored as it stands; its unmet checks count as failed.
3. A session that ends its turn without finishing gets one fixed prompt to go on, the same text in every future, and is
   then scored.
4. **The closed list of set-up faults.** Only these four: (a) the machine slept or lost the network; (b) the plan's usage
   limit stopped the call; (c) the runner or the judge crashed; (d) a setting of the manifest was not the one written. A
   run hit by one of these is run again from the same point; both attempts stay in the log and the second is the one
   analysed; the rule is the same for every future.
5. Anything else that stops a run is that future's outcome.
6. Nothing is excluded after results are seen. If the instrument itself is changed after the look of section 5 point 5,
   the data gathered before the change are set aside for every future alike.
7. If set-up faults hit more than one run in ten, the runner is repaired and shaken down again before more is spent.

## 7. What is kept and the analysis program (D12)

- On a shared branch before any verdict is shown: the runner; the jobs with their rules, reference solutions and changed
  versions; the checks and the log of their proving; every run's manifest; the usage of every call; the hook and store
  logs; the judge's raw results; the analysis and its output; the verdict. Transcripts as archives with their hashes in
  the manifest.
- One departures list: `research-tree/build/ctree-tester/DEPARTURES.md`.
- A run's figures are what the analysis program prints from the logs on the branch; nothing is reported from memory. A
  figure that cannot be reproduced by running it is withdrawn.
- **The analysis program:** `research-tree/build/ctree-tester/analysis/analyse.mjs` (node, no dependencies, no network),
  tested by `analysis/selftest.mjs` on synthetic records in `analysis/fixtures/`.
  - Shake-down: `node analyse.mjs --root <run folder> --mode shakedown`
  - Campaign: `node analyse.mjs --root <run folder> --mode campaign --look first|final` (any other look is refused)
  - Options: `--foundation 3`, `--per-third 6`, `--alpha 0.05`, `--out <file>`. The output carries the sha256 of every
    input file.

## 8. The processes and the order at a copy point (added before freezing, version 1)

- Every trial process starts as `DEPARTURES.md` lines 16 to 19 and 40 fix: Opus 5.5, effort high, `--autocompact 400000`,
  `--strict-mcp-config --setting-sources project`, one settings file (auto memory off; *fresh* adds the tree's hooks),
  `--permission-mode acceptEdits --allowedTools Bash PowerShell Edit Write`. *summary* is `/compact` on a fork, then the step.
- At a point, in this order (line 34): the entries copy of the boundary; *summary* x2; *stay*, then the state after its step
  is kept; *fresh* x2 and *empty* x1; the kept state restored for the donor's next step. Every future starts from the same
  snapshot, its hash checked. Every first call after a point carries the seconds since the donor's last call beside its
  cache read and creation, so the cache life is measured and stage 1 priced counted and at the meter's weights.
- The shake-down (D13 stage 0 point 4): job one, order ABC, steps F1 to A3, one set of copies before A3, all four futures.
  Its figures are counts for pricing and for the instrument; no difference between futures is read from it.
