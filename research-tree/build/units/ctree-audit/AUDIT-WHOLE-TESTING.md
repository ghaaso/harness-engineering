# Audit, part 2: the session tree's testing end to end, the build against the architecture, what is written down

Session d14462de (kind refute; Fable 5.2), 11 December 2026, on the owner's words of 10 and 11 December (verbatim in
`research-tree/build/CTREE-TEST-LEADS-2026-12-11.md`, its first section and sections E and F) and his question to this
session: "did you check if the architecture was even properly built? are misbehaviors documented?". Part 1 is
`AUDIT.md` beside this file (the stage 3a result). Cap raised by him to 23 M tokens.

Read for this part, in full: all 16 notes files of the build on `origin/work/2026-12-10-context-tree` (commit 2a64d2fb,
under `research-tree/build/ctree/`: `counts/NOTES.md`, `NOTES-0.3a.md`, `NOTES-0.3b.md`; `lookup/NOTES-1.1a.md`,
`NOTES-1.1b.md`; `maps/NOTES-1.3.md`; `store/NOTES-1.4.md`, `NOTES-2.1.md`, `NOTES-2.2a.md`, `NOTES-2.2b.md`,
`NOTES-3a.2.md`; `hook/NOTES-1.2.md`, `NOTES-2.3.md`, `NOTES-2.3c.md`, `NOTES-2.8.md`; `window/NOTES-3a.1.md`); the
design's blocks D1 to D11; the first design's part on the line and on what its pilot must test; the 31 leads. Code was
opened where a statement needed it. Paths below are under `research-tree/build/ctree/` on her branch unless they start
elsewhere. Short names as in part 1 (plan, design, pipeline, first design, brief). **[r]** read at the place given;
**[c]** computed here from the report's figures; **[u]** could not be checked. The leads file's 31 leads were checked
against these files; where one is confirmed or corrected it is named (L2, L7 and so on).

## The three answers

1. **Was each part judged on what it is for? No.** His purpose is output quality and no context rot, kept by itself,
   with cost only required to stay that of a regular session. At every stage the rule that decided what was built or
   kept was tokens or time. Quality was read as a side count, on too few events, or not at all; rot was never measured.
2. **Was the architecture built? Partly.** Of the 32 parts in the table below, 12 are built as designed, 8 in a narrower
   form, 4 are built and were never exercised in a trial, and 8 are not built, the routing (his split and merge) among
   them. What ran in the trials is a hook that delivers stored notes and refuses forbidden acts, a write path, and a
   hard line.
3. **Are misbehaviours written down? Piece by piece, yes, and well; as a whole, no.** Every notes file lists its
   choices where the design is silent and what is not yet known, and every trial fault found is written up with its
   cause and fix. But the four verdicts that cut parts, the job files and every run log are on no pushed branch, there
   is no one list of departures from the architecture, and five departures are in the notes without being marked as
   such.

## Where the purpose left the pass rule

| step | what it says | where |
|---|---|---|
| his words, 2 December | the point is the best range, kept by itself; the hope of saving cost is taken back in the same breath ("No, but no less context would not be processed. It would just be we would always be in the optimal range") | brief lines 52-59 |
| the brief | "chiefly fewer hallucinations ..., fewer tokens ..., and never needing to compact": tokens become a chief aim | brief lines 12-14 (L26) |
| the first design | "Hand-over fidelity first: his first aim is hallucinations ... Then tokens"; two refutation lines, fidelity before tokens; a quality line W_q ("if the quality count finds a lower fill W_q where mistakes start to rise, W_split = W_q"), "left open on purpose ... nothing on file shows it" | first design lines 1380-1392, 381-382, 417, 1330 (L27, L30) |
| the design (second) | turns to the tokens a call carries; "Whether smaller windows lower mistakes is not shown by anything on file"; its list of what refutes it has composition, the access path, heeding, the start, tokens, entries: no line on hand-over fidelity or on quality against fill | design lines 71-78, 1136-1149 |
| the plan | stage 3a reads fidelity (line 204) and attaches its one rule to tokens: "not below the earlier-compaction arm ... the token aim is refuted" | plan lines 204, 207-208 (L28) |
| the report | headline: "The hand-over does not save tokens" | report page 1 |

His measure of 11 December: "the cost remains the same as the regular sessions, and the hallucination and the rest of
the stuff remain good" (leads file, section F). No rule of any stage has that form.

## Stage by stage: what the part is for, what its test read, what went wrong

### Stage 0: counts over past sessions

For (design lines 1108-1121): to decide between this design and the first, set sizes, and (first design lines
1367-1370) count the line per model and kind and where mistakes rise with fill.

- **S0-1. The corpus is one machine's sessions, and the line is one number for all of them.** [r] The reader ran over
  "all transcripts on this Mac": 716 files, 78,945 calls (`counts/NOTES.md:115-119`; repositories under
  `/Users/eash/Repos`, `counts/NOTES-0.3a.md:143-158`). The first design's step 0 names "the transcripts on this PC"
  (line 1367). The line's constants are "the corpus' medians" per kind main or helper, no split by model or job
  (`counts/NOTES-0.3b.md:111-113, 132-134`); the result, 133,532, is fixed in `window/line.py:22` and was applied to
  Sonnet job sessions. The first design asks for "W* per model and kind of job" (line 381); his words: the threshold
  "may depend a lot on which model is being used" (brief line 30). (Confirms L30; corrects L4: the corpus is her
  machine's sessions over several repositories, not the owner's.)
- **S0-2. Routing was dropped on a token replay that its own notes say leans to "stay".** [r] The replay's unit of
  work is a run of calls in one folder: "Many boundaries ..., so the test is asked often; a unit with a small m makes
  it say 'stay'" (`counts/NOTES-0.3b.md:126-127`). It "only chooses between staying and a fresh window": no merge, no
  choice among windows, no time (`:184-186`). The plan's row then keeps only the line if "the routing test gives the
  same tokens as a fixed line" (plan line 130), and the report says 3b stays not built "unchanged from stage 0". The
  verdict with the numbers is on her machine [u]. Routing's purpose in the design is to replace a window at a boundary
  of locality before it fills; whether that keeps quality cannot be read off a token replay. (Confirms L2.)
- **S0-3. The check of names was dropped on a count of file paths only.** [r] "Shrunk by V (count 4 refuted for
  paths): no check of names" (`hook/NOTES-1.2.md:9-10`). The count's own "Not covered: symbols named in an edit and
  entries or rulings cited ...; a name that exists and is the wrong one" (`counts/NOTES-0.3b.md:79-81`). The design's
  check covers "a path, a symbol in an edit, an entry or a ruling it cites" (design lines 476-478) and is one of its
  three mechanisms for his first aim (lines 76-78). The part aimed at made-up names was cut without counting made-up
  symbols.
- **S0-4. The one count that touches rot was not used.** [r] The reader reports mistakes per 100 calls by band of
  window size, a mistake being "an act with an error result" (`counts/NOTES.md:96-98`): tool errors, not wrong work,
  and not "inside stretches of the same age" as the first design asks (lines 1368-1369). The switch point stayed the
  token line. What the count showed is in the verdict [u].
- **S0-5. The counts were reviewed once, repaired, and the repairs not shown on data in the notes.** [r] The review
  found four faults (`counts/NOTES.md:122-128`; `counts/NOTES-0.3a.md:276-333`): the dead share of a long window too
  low ("the old and new dead share are not computed here"; the review's estimate 0.11 to about 0.16), and a read rule
  under which 107 of 112 sampled needs were wrongly counted ("no run on real data was made for this repair", the
  earlier totals "no longer stand"). The full run and its verdict followed and are not on the branch [u].

### Stage 1: the hook at the act, with and without, on one long session

For (design lines 1122-1124, 1142-1143): do sessions act against a binding less when it is delivered at the act
("heeding"); names corrected; deliveries used; fewer calls to the first change.

- **S1-1. The first trial run broke.** [r] "31 of the 39 trial events sent nothing" (the added text went over the
  platform's cap) and "each call took about 15 s on the real map", up to 60 s against a 30 s timeout; the code needed
  over 2 GB and was killed on 6 events (`hook/NOTES-1.2.md:206-232, 301-310, 390-391`).
- **S1-2. The second run was two sessions of about 18 hook calls.** [r] 35 events (17 and 18), the two sessions' wall
  time 187 s together, "none refused" (`hook/NOTES-1.2.md:427-443`). The plan priced four sessions of 14 M tokens
  (plan, row 1.6). With no refusal and so few acts, whether sessions heed a delivered binding could not show. What
  the verdict says on it is on her machine [u]. (Answers L5's open half: the with-and-without pair ran, small.)
- **S1-3. What stage 1 decided was time.** [r] The hook took 12.1 % of the sessions' wall time against a line of
  10 %, so code candidates were switched off at every act (`hook/NOTES-1.2.md:403-413, 439-443`). From here on the
  tree delivers stored notes only.

### Stage 2: the write path, one job with two successors

For (design lines 1125-1126, 1147): do wrong entries stop reaching a successor; rework; tested and witnessed against
latest-wins.

- **S2-1. The tested arm waited on its own filing command for a third of its time.** [r] "tested `file` calls
  144-331 s, 32 % of the tested wall" (`hook/NOTES-2.8.md:3-4`); the cause was the build's own map being built twice
  at once, "that, not the gate" (`:124-129`). 8 filing calls were denied by the platform's command check and 3 failed
  on a missing `timeout` program; one step got no entry (`:119-123, 176-192`). The fix was checked by replay; the
  trial was not run again, and the new filing form had "no Claude Code session" behind it before stage 3a
  (`:233-235`).
- **S2-2. The store could not mark an entry wrong, and trusted almost everything.** [r] A delivery counts as a use:
  every entry "the hook delivered to the session since the last place commit" gets a witness when the tests pass, and
  one witness settles (`store/feed.py:11-14, 126-128`; `hook/NOTES-2.3.md:100-102`; `store/NOTES-2.1.md:136-138`). "A
  failed run witnesses nothing and marks nothing against" (`store/feed.py:15`; `hook/NOTES-2.3.md:108`), where the
  design counts a delivered, used entry followed by a failed check against it (design lines 609-610). Result: "every
  filed entry got a witness", no mark against in any of the four journals (`store/NOTES-3a.2.md:98-105`). The stage's
  own question could then only be answered by a count outside the store (the job's done-check), which is on her
  machine [u].
- **S2-3. One job carries stages 2 and 3a.** [r] Stage 2's job is "memory-bench P1 to P6" at base 8e52a521
  (`hook/NOTES-2.3.md:35-36`; `hook/NOTES-2.3c.md:92-95`), the same job, store and checks as stage 3a's deciding job,
  and its `check_done.sh` is already named in stage 2 (`hook/NOTES-2.3c.md:133, 139`). Whether the faulty line was in
  it then is not visible [u]. (Bears on L12, L19.)

### Stage 3a: the line, the hand-over, upkeep, the trial

For (his words): a new window with a note "is meant as a technique to avoid passed down context rot". For the design
(lines 64-67, 687-688): the line is the backstop of the routing.

- Part 1 has the faults inside the runs (L12 to L16 confirmed; L13 sharpened: the rule can only fire in a new window).
- **S3-1. Rot was not measured, in any arm.** [r] The measures are tokens, steps accepted, time, and what the next
  window needed. The plain arm's largest window was 229,784 tokens, 23.8 % of where it compacts (report page 1); both
  other arms switch at 133,532. No window ran long and full. (Confirms L20, L31.)
- **S3-2. No run without the tree.** [r] "The tree ran in all 12" (report page 4). (Confirms L5.)
- **S3-3. Fidelity was read on half the size the first design asks, by one reader an arm.** [r] First design lines
  1343-1345 (a reader's check on a prompt frozen beforehand, every statement and every open loop) and 1396-1397 ("Ten
  hand-overs an arm show a halving only if ..."). The trial had 5 hand-overs and 5 summaries (report page 1), 46 and 47
  needs "read by one reader each". And the note was the packet alone (part 1, D2) with a wrong check's results in it
  (part 1, T1). (Confirms L21, L29.)
- **S3-4. Upkeep, promotion and the set points were built and switched off for the trial.** [r] "In every arm's hook
  config, every run: freeze true" (`store/NOTES-3a.2.md:116-121`). On stage 2's journals no set point would have moved:
  the counted error pairs "are empty or one-sided" (`:102-107, 150`). That is the design's own refutation line for
  self-tuning ("the counted errors are too few ... per job", design lines 894-896), met in a dry run and not reported
  as a result. (Confirms L8.)
- **S3-5. By his measure the hand-over cost about what the plain arm cost.** [c, report page 1] Counted tokens per
  accepted step: 2.18 M against 2.44 M on the long job (11 % fewer), 0.58 M against 0.65 M on the short one (10 %
  fewer). On the meter: 4 % more and 8 % fewer. All inside the spread between two runs. The plain arm is not a regular
  session (S3-2).

## The build against the architecture

States: **built** as designed; **narrower** than designed; **idle**: built and never exercised in a trial; **not
built**. The pipeline's lanes (pipeline lines 714-747).

| lane and part | state | as built | where |
|---|---|---|---|
| window: start, catalog per kind | not built | cut by the stage 0 verdict | `store/NOTES-3a.2.md:8` |
| window: start, area record | not built | the job runner (kit v2) does not exist | plan lines 192-195 |
| window: start packet | narrower | binding entries at `.` only; the job's opening prompt is not in it | part 1, B4 |
| window: hook at each act | built | resident server after the first trial's faults | `hook/NOTES-1.2.md:252-268` |
| window: delivery at the act | built | stored entries only since 5 December | `hook/NOTES-1.2.md:405-413` |
| window: refusal of a checkable binding | built | six check kinds; 16 of the job's 17 checks armed by four tests | `hook/NOTES-2.3c.md:105-127` |
| window: check of names | not built | S0-3 | `hook/NOTES-1.2.md:9-10` |
| window: read cut | narrower | never cuts a file that a delivered entry rests on whole, "as the trial store's traces all do" | `hook/NOTES-1.2.md:148-157` |
| window: large output kept in the record | not built | "not in the row" | `hook/NOTES-1.2.md:174-177` |
| window: bulk work in a child window | not built | the same | the same |
| window: the entry at each place | narrower | asked by a prompt, not forced (the design keeps "the entry forced at every place boundary", line 614); a step went without one | `hook/core.py:271-273`; `hook/NOTES-2.8.md:119-121` |
| window: route the next unit (stay, split, merge) | not built | S0-2 | plan line 130 |
| window: backstop line | narrower | stops the step in hand; no drain | part 1, B2 |
| window: compaction blocked | built | by a setting, probed | `window/NOTES-3a.1.md:69-89` |
| window: the keeper that starts successors | narrower | a relay that never restarts a window that stops early | part 1, B1 |
| lookup: question record | built | scrubbed first | `lookup/NOTES-1.1a.md:58-62` |
| lookup: candidates among entries | built | by place, area, reach, rare names, handles; no filters at inner nodes | `lookup/NOTES-1.1a.md:52-54` |
| lookup: candidates in code | idle | built, then switched off after stage 1 | `hook/NOTES-1.2.md:405-413` |
| lookup: check of each candidate | built | stale by trace against the work tree | `lookup/NOTES-1.1a.md:105-110` |
| lookup: binding first | built | never scored or cut | `lookup/NOTES-1.1b.md:34-35` |
| lookup: score and cut | narrower | an untrained rank order; the cost rule applies only with a trained ranker, so never; the floor unset | `lookup/NOTES-1.1b.md:39-50` |
| store: journal, nothing overwritten | built | one chained file | `store/NOTES-2.1.md:82-89` |
| store: test at entry | built | scrub, form, names on the map, repeat, contradiction | `store/NOTES-2.2a.md:50-88` |
| store: unconfirmed is a hint | built | | `store/NOTES-2.1.md:59` |
| store: trust by witness | narrower | S2-2: any delivery before a passing run is a use | `store/feed.py:11-14` |
| store: marks against, contested | narrower | never from a failed check; only by a second reader's command | `store/feed.py:15` |
| store: a second reader (lens) | idle | the command exists; none ran (no mark against in any journal) | `store/NOTES-3a.2.md:104-105` |
| store: invalidation by events | built | by trace and by escape; blind to an entry that rests on no file (the re-check queue is not built) | `store/NOTES-2.2b.md:68, 173` |
| store: upkeep, promotion, cold | idle | run at idle; "nothing reads views yet"; a promoted entry is loaded nowhere | `store/NOTES-3a.2.md:28-29, 57-61` |
| store: set points by feedback | idle | 3 of 9 have a counted pair; frozen in the trial | `store/NOTES-3a.2.md:41-50` |
| trained ranker slot | not built | stage 4, waits | plan line 54 |
| the job runner (kit v2): ledger, dispatcher, loader, checks | not built | stood in by the trial's runner, a state file, a commit-message pattern and `pytest` on an archive | `hook/NOTES-2.3.md:35-36, 55-61, 88-89` |

Within what is built, the code matches its notes wherever this audit opened it, and each piece's tests were checked
against wrong versions of the code (for instance 27 of 27 caught for the journal, `store/NOTES-2.1.md:100`). The
tests are on hand-made fixtures; the trials were the first run on real work for most pieces, which is where the
stage 1 and stage 2 faults showed.

## Are misbehaviours written down

**Written down, with cause and fix.** [r] Stage 0's four review faults and repairs (`counts/NOTES.md:122-128`;
`counts/NOTES-0.3a.md:276-333`). Stage 1's two trial faults, their causes by profile, the fixes and a check that
results stayed the same (`hook/NOTES-1.2.md:204-393`). Stage 2's slow filing with its cause, and the nine denied or
failed filing calls one by one (`hook/NOTES-2.8.md:115-129, 176-192`). The first hand-over try that never crossed its
line (`window/NOTES-3a.1.md:109-112`). Every notes file has "Choices (where the design is silent)", about 180 in all,
and "Not yet known". The stage 3a report names the done-check fault, three misbehaviours and what it did not check.

**Not written down anywhere that is pushed.** [r] The verdicts of stages 0, 1, 2 and 3a (`~/ctree-build/VERDICT-*.md`),
which decided to cut the check of names, the catalog, the filters, the routing and the code candidates: the notes
cite them by line and do not carry their figures. The job files (`JOB.md`, `BINDING.md`, `FORMAT.md`,
`check_done.sh`), the trial runner, every run log and transcript.

**In the notes, but not marked as a departure from the design.** [r] The line without a drain (given as kit v1's
form, `window/NOTES-3a.1.md:31-32`). A delivery counted as a use (`hook/NOTES-2.3.md:100-102`: "a delivery counts as a
use here"). No mark against on a failed check (`:108`). The entry asked for and not forced. The relay's stop
(`window/NOTES-3a.1.md:132-133`). There is no single list of what was cut or narrowed; this table is the first.

## What could not be checked

- The four verdicts, so: the figures behind every cut (S0-2 to S0-5), what stage 1 found on heeding (S1-2), what stage
  2 found on wrong entries (S2-2).
- The job files and the done-check of stages 2 and 3a (S2-3); the runner; the logs and transcripts of all 28 trial
  sessions (4 in stage 1, 12 in stage 2, 12 in stage 3a).
- Nothing was run. The build's 419 tests were not run here; the code was read only where a statement needed it, so
  "built" in the table means built as its notes say and as far as the code was opened.

DONE
