# Audit: the session tree build and its stage 3a test

Branch `origin/work/2026-12-10-context-tree`, commit 2a64d2fb (Eashah). Session d14462de (kind refute; Opus 5.5, then
Fable 5.2 on the owner's switch), 10 to 11 December 2026. Read only: her branch through `git show`; the 4-page report
(`C:\Users\User\Downloads\ctree-stage3a-report-2026-12-10.pdf`, rendered as page pictures); what she was handed
(`handover/context-tree-build-2026-12-02/`); the brief and the designs. Nothing was run and nothing of hers was changed.
Paths on her branch are under `research-tree/build/ctree/` unless they start elsewhere.

**Part 2** (added 11 December on the owner's word: the whole testing stage by stage and each part against its purpose,
the build against the architecture, and whether misbehaviours are written down): `AUDIT-WHOLE-TESTING.md`, beside this
file.

Short names. **Plan**: `handover/context-tree-build-2026-12-02/01-plan/CONTEXT-TREE-BUILD-PLAN.md` (the same blob on her
branch and here). **Design**: the window part,
`handover/context-tree-build-2026-12-02/03-architecture/window-part/CONTEXT-TREE-2-HYPOTHESIS-2026-12-02.md`.
**Pipeline**: `docs/program/hypotheses/CONTEXT-TREE-PIPELINE-2026-12-02.md`. **First design**:
`docs/program/hypotheses/CONTEXT-TREE-HYPOTHESIS-2026-12-02.md` (on this PC only). **Brief**:
`research-tree/build/briefs/CONTEXT-TREE-BRIEF-2026-12-02.md`.

How each statement is known: **[r]** read in the file and line given; **[c]** computed here from the report's own
figures (an estimate, not a test); **[u]** could not be checked (the last section says why).

## The answer

**Partly. Faults of the build and of the test carry about 12 to 37 of the 48 points; the direction is the test's own.**

- [c] A model call cost the same on both sides: 96 to 99 K counted tokens in each of the four job-A runs (A-C1 97.8 K,
  A-C2 96.1 K, A-W1 98.7 K, A-W2 96.6 K; the report's "Tokens" over "Calls"). The whole gap is the number of calls per
  finished step: 22.3 for the hand-over (201 calls, 9 steps) against 15.2 for compaction (182 calls, 12 steps).
- [c] **12 to 20 points, and all 3 unfinished steps,** come from one run, A-W1, that stopped after 3 of 6 steps: its
  third window ended after 7 calls, 2 of them refused, and the relay never restarts a window that ends below its line
  with the job not done (B1). Finished at what steps 4 to 6 cost in the other three runs, the arm comes to +28 % to
  +36 % and 12 of 12 steps.
- [c] **0 to 11 points** may come from the faulty done-check: corrected in the scoring, not in the work. A new
  window's packet lists what is still open from the check's result, so A-W2's new windows were told P1 and P2 had
  failed. Only the hand-over arm took the check as an input (T1).
- [c] **0 to 8 points** come from 11 acts refused by stored rules, all in the two hand-over runs, none in the four
  other job-A runs. The rule behind 10 of them can only be broken by a new window (T2); 3 refusals fell before any
  hand-over, where both arms should behave alike (T4).
- [c] **About 4 points and an unknown amount of redone work** come from the line stopping steps mid-way. The design
  keeps the first design's "drain" (no new step at the line, the step in hand finished); the build stops every act at
  the line itself, the form the first design had ruled out (B2). All four job-A hand-overs fell inside a step.
- These overlap and do not add. [c] Taken out at their upper estimates they leave the hand-over at about +11 % on job
  A; at their lower estimates, +36 %. Either is inside the spread between two runs of one arm (21 % between the two
  compaction runs, 53 % between the two hand-over runs, 9.6 % between two job-B runs that never switched), and with two
  runs an arm the report's own chance of the split is 1 in 6. No reading of this test makes the hand-over cheaper than
  compaction on job A; none measures how much dearer it is.
- What was tested is the design's backstop line, with the start packet alone: no routing, no catalog, no site prefix.
  By the plan that narrowing followed stage 0's verdict and is not a fault (D5). The result is about the line as built,
  not about the tree's routing, merging or start.

## What she was handed

`handover/context-tree-build-2026-12-02/`: the plan, the orchestration guide, the pipeline, the design (second design),
kit v1 and kit v2, the store design, the ranker, the records cited. [r] Its `00-README.md:29` names the second design as
"the" design for stages 0 to 3. **The first design is not in the folder and not on her branch.** The design leans on it
for the line ("as H has it", line 687; "the drain; the hook that holds the line; the keeper", lines 696-698). This
bears on B2.

## Findings by kind, the strongest first

### Kind 1: faults of the build

**B1. A window that stops early ends the run with the job not done.** Design: allowed, not asked.
- [r] `window/relay.py:40-41`: `if not rec["crossed"]: return {"stop": "ended", ...}`; docstring `:17-19`;
  `window/NOTES-3a.1.md:23` ("window k never reached its line? stop 'ended' (not replaced)") and `:132-133` (choice 6:
  "3a.4's runner decides what to do then"; the runner is on no branch [u]).
- Measured against: the design's D8 point 9 (lines 696-698) keeps "the keeper that starts successors without anyone
  typing"; it says nothing of a window that ends below its line with work open.
- What followed [r, report page 3]: A-W1's third window ended after 7 calls, 2 of them refused; P4 to P6 were never
  built. That is all 3 of the arm's unfinished steps; A-W2 finished 6 of 6.
- Share [c]: steps 4 to 6 took about 1.0 M tokens a step in A-C1, A-C2 and A-W2 (read off the page 3 chart); 1.47 M
  (compaction's mean) as a high bound. A-W1 finished at that cost gives the arm 1.88 to 2.00 M a step: **+28 % to +36 %
  instead of +48 %: 12 to 20 points, and all 3 unfinished steps.** Stock and compaction would also have ended had their
  sessions stopped early; none did, and none met a refusal.

**B2. The line has no drain: it stops the step in hand.** Design: asked for the drain; the plan named the ceiling; the
build followed the plan.
- [r] `window/line.py:131-150`: at or past 133,532 tokens every act is refused but commit, note and filing, wherever the
  session is; `window/NOTES-3a.1.md:31-32` ("as kit v1's `kit-window-ceiling` (RULES K7)"); choice 1 (`:120-122`): the
  line holds "one call late at most". No warning before the line, no band above it.
- Measured against: the design's D8 point 9 keeps "the drain; the hook that holds the line" (lines 696-698) and point 6
  keeps the line "as H has it" (687). The first design defines both: at the line the session "stops intake", lets
  running work finish or parks it, and "work that cannot be parked is finished past W*, up to the band's top"
  (first design lines 634-638); its hook "warns some calls before the line. At the line it refuses a new place. Past the
  band's top it refuses everything but the entry of the place in flight" (1013-1018). It lists stopping work at the line
  as alternative (f1) and rules it out: "the act in progress is redone at a full start" (576, 586).
- Why the build differs: the plan's row 3a.1 names `kit-window-ceiling` (plan line 200); the design's D11 point 4 says
  the backstop's pieces "exist or are settings" (928-929); kit v1's hook refuses "every call but the hand-over" past the
  line (`handover/context-tree-build-2026-12-02/06-kit-v1/harness-kit/README.md:103`). The first design was not handed
  over.
- What followed [r, page 3 chart]: all four job-A hand-overs fell between two step commits (A-W1 inside P2 and P4, A-W2
  inside P2 and P3); the step in hand went to the next window as a three-line note. 6 acts were refused by the line, 5
  on job A.
- Share [c]: the 5 refused calls, about 0.5 M tokens: **about 4 points**; the work redone on a step cut mid-way is in
  the hand-over arm's extra calls and cannot be separated from the report's figures [u]. Stage 0's own replay that kept
  the line modelled a hand-over "at the first boundary at or above" it (`counts/NOTES-0.3b.md`, choices 1 to 4, lines
  126-134), so the test priced a harsher line than the one stage 0 kept.

**B3. The note crosses into the next window unchecked.** Design: allowed by D8 point 6, at odds with D7.
- [r] `window/packet.py:52-74` checks the note's form only (`step:`, `next:`, optional `files:`, at most 1,500
  characters); `:131-133` copies its text into the packet.
- [r, report page 4] A-W2's note said a check had passed "this session"; in the new session that was false, and 4 writes
  were refused for it (inside T2's 11).
- Measured against: the session "adds what only it knows" (D8 point 6). The design's rule that what a session learned
  is trusted only after a witness (D7; design lines 61-63) is not applied to the note. Share: inside T2's.

**B4. A new window gets the packet as its only prompt.** Design: asked for "what binds everywhere"; the build narrowed
it.
- [r] `window/NOTES-3a.1.md:26-27` ("with the packet as its first and only prompt"); `window/packet.py:125-152` builds
  from the job's state file, the note and the store only; choice 5 (`NOTES-3a.1.md:130-131`): "what binds everywhere" =
  settled binding entries at `.`, plus handed-over entries.
- Measured against: T2 holds "the range, the open items with their next step, what binds everywhere and no key can
  bring" (design line 218). What the opening prompt told window 1 and no store entry or state item holds never reached
  windows 2 and 3.
- Whether the opening prompt held anything they needed: the 3a.4 prompts are on no branch [u]. It bears on "needs
  carried 25.5 %" and "A-W2's first packet carried none of its 17 needs"; not separable.

**B5. A stored fact the job made false stayed marked valid.** Design: forbidden (the pipeline's J7, lines 380-401).
- [r] `store/invalidate.py:96-104` marks an entry when a landing changes an item of its trace (a span, or a file by its
  blob in the map's files table, `:43`); `:105-112` when a change escapes to a user in its reach; called at a place
  commit (`store/feed.py:109-113`). An imported entry carries the trace its hand-made record gave it
  (`store/importer.py:22`).
- [r, report page 2] `ks-steps-open-at-base` went false in 6 of 6 job-A runs; the store marked it in 1 (A-W1).
- Why 5 runs missed it needs the entry's trace: the job's store is on no branch [u]. The plan file itself is in the map
  (Markdown is kept), and the lookup labels an entry stale as soon as a traced file's blob differs
  (`store/NOTES-1.4.md:61-63`), so an entry that stayed valid while the plan changed most likely carried no trace on it:
  it rested on nothing a program could see, the case J7 names as its own refutation line (pipeline line 401). Seen in passing: files in a code language with no offline grammar (shell, Go, Rust and others) are
  left out of the map (`maps/core.py:119-137`; `research-tree/build/model2/filefind/parse/spans.py:62-83`), so an entry
  resting on one can never be marked by its trace. Not shown to bear on this test.
- Share [c]: the stale fact stood in both compaction runs too, so it is not a source of the gap between the arms, unless
  it reached packets (`window/packet.py:105-122` carries settled binding entries at `.`) [u].

### Kind 2: faults of the test

**T1. The faulty done-check reached the hand-over arm's work; re-scoring cannot take that out.**
- [r] `window/packet.py:84-85` sorts the job's steps into done and open by the state file's status; `:93-95` writes each
  open one as "Next: build it until its test passes: ...". Nothing on the branch writes that status (the hook only
  reads it: `hook/place.py:287`): the 3a.4 runner does, with the job's done check (`window/relay.py:15-16, 38`). The
  report (page 4): "The faulty check also reached A-W2's packets, which told the new windows that P1 and P2 had failed."
- [r] The report's correction itself is supported: job A's plan at its base
  (`git show 8e52a521:work/memory-bench/PLAN.md`, on `origin/memory-bench`) names the command `mem` in 13 lines and
  `mem.py` in none; its done column for these steps is "`pytest memory/` green" (lines 467-469). The faulty line,
  `trial3/A-memory-bench/check_done.sh:79`, is on no branch [u].
- Measured against: one judge for all arms (plan lines 204, 207; design lines 1130-1134). Compaction and stock never
  read the check while they worked.
- Share [c]: A-W2's second window took about 2.6 M tokens to its P2 commit, against about 1.2 to 1.6 M for P2 in the
  compaction runs (chart, so rough). If 0 to 1.5 M of A-W2's tokens went into steps it was wrongly told had failed, the
  48 % becomes 37 % to 48 %: **0 to 11 points**. A-W2's transcripts would settle it.
- The report's two readings need A-W1 to pass both the `mem.py` form and the `mem` form (its pooled statement holds only
  if A-W1 keeps 3 steps under the faulty check). How it did is not visible [u].

**T2. The store holds a rule that only a new window can break; compaction escapes it.** Design: silent (allowed).
- [r] `hook/refuse.py:12-13, 203-213` (recheck_first: a write in reach is refused unless an earlier Bash call of the
  session matched the check of the last step ticked at its start). `hook/session.py:26-45`: "the session" is the Bash
  calls in the current window's own transcript. After a compaction the transcript still holds the earlier check, so the
  compaction arm never meets the rule; every new window starts with an empty history. The rule was armed on 5 December
  for stage 2's job, the same job and store (`hook/NOTES-2.3c.md:126`), and firing in a session without the re-check is
  what it was armed to do (`:146`: "as it should").
- [r, report pages 2 and 4] 10 of the 11 refusals were `ks-recheck-first`, 8 of them in new windows; 2 of the 7 calls of
  A-W1's last window were refused before it ended (B1).
- What follows: the same store in every arm, but one arm alone pays. If a successor is meant to re-run the check, the
  re-runs are the design's cost and only the refused calls are avoidable.
- Share [c]: 11 refused calls x about 97 K = about 1.07 M tokens: **0 to 8 points**, and the visible cause of A-W1's
  stop.

**T3. Two runs an arm cannot carry a +48 % figure.**
- [r] Plan line 203 (2 jobs x 4 arms x 2 runs); design line 1133 ("each job at least twice per arm"). The trial ran 2
  jobs x 3 arms x 2 runs.
- [c] Per finished step on job A: compaction 1.33 and 1.61 M (21 % apart), hand-over 1.85 and 2.83 M (53 %), stock 2.09
  and 2.86 M (37 %). B-C1 and B-W1, which never switched and so had the same treatment, differ by 9.6 %. The report's
  own chance that both runs of one arm beat both of the other with no real difference: 1 in 6.
- What follows: the plan's rule (line 207; design lines 1146-1147) is one-sided ("not below the earlier-compaction arm,
  counted and on the meter -> the token aim is refuted"), so "refuted" means "no saving was shown", which holds. "Costs
  48 % more" does not follow at two runs an arm; no interval can be given. The plan set the number of runs.

**T4. Three refusals fell before any hand-over, in the hand-over runs only.**
- [r, page 3 chart] A-W1 one and A-W2 two refusals at about 1.2 M tokens, in their first windows; the report's "8 of 10
  in new windows" leaves 2 of `ks-recheck-first` there. The four other job-A runs had none in their whole sessions.
  Before its line the hand-over arm should behave as the others.
- [r] The line arm's wider hook matcher (`window/arms.py:52-53`; `window/NOTES-3a.1.md:136`) does not explain it: the
  hook refuses write tools and Bash only (`hook/core.py:264`), which the narrow matcher already covers
  (`hook/NOTES-1.2.md:100`); the matcher was widened so that no tool passes the line (`window/test_relay.py:127`).
- [r] The rule never fires where the job's state file gives no session start (`hook/refuse.py:206-207`;
  `hook/session.py:18-23`), and nothing on the branch writes that file: the runner does [u].
- What follows [c]: if chance, the two runs that tripped being exactly the two hand-over runs is 1 in 15. If the rule was
  live in the hand-over arm only, all 11 refusals and A-W1's stop are a difference in set-up, not a cost of handing
  over. The hook logs' `refused` field and the state file of one stock run settle it.

### Kind 3: costs of the design as written (built as the design and plan say, and dear)

**D1. The gap is calls.** [c] Tokens per call were equal (about 97 K); the hand-over made 47 % more calls per finished
step. What fills them that the design itself causes is below.

**D2. The packet carries little, by design.** [r] With T1 not built and T0 cut (plan lines 192-195: "the start packet
T2 alone"; `store/NOTES-3a.2.md:8`), a new window starts from T2 alone, at most 9,000 characters
(`window/packet.py:36`). The design's fresh start is catalog + site prefix + packet (pipeline lines 103-104): two of
three were absent. The budget never bound ("never left an item out", report page 2), so the thin carry is what T2's
sources hold. It carried 25.5 % of the next window's needs against 52.2 % for compaction's summary of about 20,000
tokens, which also keeps a tail of 13 messages (`window/NOTES-3a.1.md:88-89`). The brief puts hand-over fidelity first
among the pilot's measures (brief lines 155-156); the report measured it.

**D3. Mistakes repeated after the switch.** [r, report] 8.4 against 3.0 per 100 calls, mostly shell forms the platform
had already refused (11 against 2). Nothing in T2 or the store carries a refused command form.

**D4. Time.** [r, report page 1] The gaps between windows were 54 % of A-W1's wall time and 18 % of A-W2's; job A took
437 s a step against 197 s. What fills a gap is in the runner [u].

**D5. What was tested is the design's backstop.** [r] The plan's 3a.1 asked for the routing test (D8) as well as the
line (plan line 200) and four arms with the routing as one (lines 202-203). The design keeps the line only as the
backstop, "a failure of the routing" when reached (design lines 64-67, 687-688). The plan's row (6) (line 130) drops
routing if stage 0's count finds it no better than a fixed line, and the report says 3b stays not built "unchanged from
stage 0". So the narrowing is the plan's; VERDICT-0.6 itself is on her machine [u].

### The three faults the report names, sorted

| the report's words | kind | the design |
|---|---|---|
| a stored rule worded for "a session" blocked the new windows | 2 (T2): test material that bites one arm | silent: allowed |
| a note saying a check had passed "this session" got the next window's writes refused | 1 (B3) | allowed by D8 point 6, at odds with D7 |
| a stored fact the job made false stayed marked valid | 1 (B5), cause not visible | forbidden (J7) |

## What could not be checked, and why

- **The test's sources.** `VERDICT-3a.6.md`, `recount.json`, `counts-3a.5.json`, the hook logs, the transcripts, the
  job's store and state files, the 3a.3 job files and the 3a.4 runner (`~/ctree-build/`, `trial3/`). Looked for on all 12
  branches of `origin` after a fetch on 10 December: none holds a stage 3a.3 to 3a.6 commit, a verdict or count file for
  it, or a `check_done.sh`; the session tree branch ends at 3a.2 (cad7e9ea, 9 December 22:22 +0500);
  `work/kit-v3-build` holds no session tree file. So every figure of the report was checked for its arithmetic only: the
  per-step figures, the sums (93.6 M tokens, 2,199 hook calls, 650 deliveries, 94 filings, 11 and 6 refusals) and every
  percentage hold. None was checked against its source.
- **`check_done.sh:79`**, and how A-W1 passed both readings of it (T1).
- **The runner**: who writes a step's status and a session's start into the state file (T1, T4); what fills the gaps
  between windows (D4); what the opening prompt held (B4).
- **Why routing was dropped** (D5): VERDICT-0.6.
- **`ks-steps-open-at-base`** (B5): its claim and trace.
- **The 11 refused acts**: the report did not read them either; whether they blocked correct work is open.
- **"Needs carried"**: one reader per need, re-read by the verdict; the method is not on the branch.
- **The 419 tests**: 337 functions named `test_` are under `research-tree/build/ctree/` at 2a64d2fb; parametrised cases
  may make up the rest. Not run (read only).
- **Every share above** comes from the report's figures and a chart read by eye; the transcripts of A-W1 and A-W2 would
  turn them into counts.

DONE
