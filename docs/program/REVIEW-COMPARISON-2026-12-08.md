# Reviews: the thread, the site and the harness (8 December 2026)

A comparison and a plan. Nothing was built and nothing was run. The page for the owner is
`docs/program/review-comparison-2026-12-08/index.html`, published privately as
https://claude.ai/artifact/SfrfdhzPSpRPtVmCnFmhyn (version 1); this file is the record behind it, with the ids and
sources. The page was looked at as screenshots at 1870 px wide in light and at 644 px in dark before it was published.
Records of this work: rv1-0001 (his words), rv1-0100 (the creep gate's log count), rv1-0700 (this comparison),
rv1-0400 (the plan, untested), rv1-0500 (what is left open for his word).
Tokens of the session up to these records: 16.8 M in 55 messages (all four usage fields, once per message id; 16.2 M of
it cached reads); the designing session read the material itself and started no helper.

## 1. What was asked

The owner, 8 December 2026, with a zip of 15 screenshots and the address `https://axon.cat/`: "These are discussions
we've had on the review point, where the reviews waste a shit ton of tokens while achieving barely anything. The ROI is
absolutely horrible, and several other things as well. And I think that our harness that we're engineering does not
cover this aspect of agentic workflows. And this website I haven't gone through it. The owner said it has a lot more
information and research work that he did on here as well. So we can use all of this. Let me know, verify this against
the harness, whether we've done it or not, whether we've done it better or we've done it worse than these examples and
people, and like pick out the best ones, take inspiration from that, and like we can plan out how we can make our
harness even better."

## 2. The answer in short

- The harness covers more of this than he thought. It limits reviews with a hook (no review of unchanged work, no
  panel, no review of a review, no third review, no repair round on small findings), and a review here is blind, lists
  only breaking faults and has to show each one. On these points it is level with the best advice in the thread or
  ahead of it, because the thread does it by prompt and the harness by a hook.
- It does not cover two things, and the thread is ahead on both. Nothing decides when a review is due: the rule is
  written, and the harness's own enforcement table says no script can make that judgment
  (`research-tree/build/ENFORCEMENT-TABLE.md` line 97). And nothing counts what reviews find, so no number feeds back
  into the next decision. The five ideas where the thread or the site is ahead all come down to these two.
- His sense that reviews are poor value is right for some kinds of work and wrong for others, by the harness's own
  records: a blind review costs about a third of what the unit it checks cost to build (10.6 M against 32.3 M tokens,
  medians, r57-0173); in the build of the harness's own tooling 7 of 20 finished units were contradicted by a later
  check or reviewer, 5 of them seriously (t7-0100); on screen work he ruled reviews out himself (r58-1007, r57-0066).
  That spread is the reason the decision has to be computed per kind of work.
- Of 29 ideas compared: the harness is ahead on 4, level on 13, behind on 5 (all in the plan), 3 are open and need a
  measurement, 4 are not taken, each with its reason.

## 3. Sources and how far each was read

**The thread.** r/ClaudeCode, the owner's own post (the comments are two days old on 8 December 2026). 15 screenshots
in `WhatsApp Unknown 2026-12-08 at 4.46.26 PM.zip` in his Downloads folder; all 15 read by this session. They are not
copied into the repository: one carries a private notification. Commenters: loxai (the owner of the site), nmkd,
drahgon, Technical_Eye_2390, sparetokens_ai, Starks1293, vpanyushenko, Simple-Bedroom5606, RE-call, Ok-Form1598. Two
comments are cut off by the screenshots (RE-call after "mark it confirmed", Starks1293 after "a short list"). One
comment tells a story about a study at a large company that is not checked here, and names a tool this session could
not identify. Every figure in the thread is the poster's own report.

**The site.** `https://axon.cat/`, fetched 8 December 2026 with curl, 44 files (the front page, its `llms.txt`, 33
presentation pages, one showcase page, the blog page and 9 wiki files); the front page's index names about 168 files.
- Read in full by this session (page text and the text held in scripts): the developer page, the operations page, the
  verification-loop showcase, the technical documentation page, the tools reference, the wiki index, the two
  comparison pages against other tools, the baseline comparison, the architecture page, the technical overview, the
  pain-points page, the literature page (which holds most of the review design), the context and journaling page, the
  power-nap page, the reflex page, the reconsolidation page, the night-research page, the older-AI page, the prompt
  recipes page, the compression page, the community pitch page, the wiki articles on rooms and on working rules.
- Scanned by keyword only (review, test, verify, budget, cache, rollback, approve, gate and similar): the inventor
  page, the shader-field page, the full feature deck, the product page, the API keys guide, the legacy landscape page,
  the brain analogy page, the sandbox page, the two mathematics pages, five wiki explanation files, the presentation
  hub and the front page's own script text.
- Not opened: the other files (civic and school projects, accessibility hardware, games, 3D and audio tools, hardware
  kits, the offline zip). They are not about agent workflows.
- What the site is: the description and pitch of one person's own IDE. Its figures (for example the token savings it
  states, a reliability percentage, tasks per unit of cost) come with no method on the pages read, and several of its
  "benchmark" pages are scripted demonstrations with fixed outcomes. Under rule 9 only mechanisms were kept.

**The harness.** Opened in this session, from the files: `CLAUDE.md` rules 7 and 8; `.claude/hooks/creep-gate.mjs`
(header and its log), `.claude/hooks/tier-routes.json`, `harness-kit/ORCHESTRATION.md` section 6,
`research-tree/build/ENFORCEMENT-TABLE.md`, `research-tree/build/KIT-ARCH-CURRENT.md` section 7,
`research-tree/build/briefs/RUN-REFUTE.md`; records r57-0004, r57-0033, r57-0063, r57-0066, r57-0097, r57-0164,
r57-0173, r57-0179, r57-0190, r57-0417, r57-0518, r58-0020, r58-0111, r58-1007, t7-0100 to t7-0104, t8-0116, t9-0200,
kd1-0001, td2-0100, hc1-0110; read from documents (not read at their sources here): ld8-0109, ld8-0118, lc4-0116,
lc4-0117, lc4-0127, lc3-0414, lc2-0009, x19-0451, x19-0494, x24-0402, x21-0320.

## 4. The harness's own numbers on reviews

| What | Figure | Standing | Record |
|---|---|---|---|
| Tokens of one blind Opus review of a build unit | median 10.6 M (10.0 to 13.4 M, n = 16; 5.5 to 23.2 M), planned 5.4 M; 23.6 min | measured | r57-0173 |
| Tokens of an Opus builder unit with its helpers | median 32.3 M (18.5 to 38.0 M, n = 16) | measured | r57-0173 |
| Review as a share of its unit | 10.6 / 32.3 = 33 % | computed from the two medians | this file |
| Finished units contradicted by a later gate or reviewer, the harness's tooling build | 7 of 20 (35 %), 5 serious | measured | t7-0100 |
| The same, pull requests of the product | 6 of 50 (12 %), 5 blocking; 17 more passed with fixes | measured | t7-0100 |
| The same, gate reviews of the web application | 79 of 94 reviews (84 %), 25 serious | measured; the denominator is reviews | t7-0100 |
| What showed the 7 faulty units | the whole suite at the joined head 2, mutations 2, probes on copies or fixtures 2, a model check 1 | measured | t7-0103 |
| The 7 faulty units' own tests | all passed | measured | t7-0101 |
| Contradictions an existing automatic check would have shown, the other two projects | 1 of 85 (78 of 79 and 6 of 6 came from reviewers reading or probing) | measured | t7-0101 |
| Cheap checks tried in replay | lint and types after each edit: 0 of 10 located defects; done only after a passing check: 1 of 79 | measured, a null for one form each; read from a document | ld8-0118 |
| The kit's one review | 9.10 M, 2 breaking faults shown, 4 notes left; repair 3.70 M; the job 95.62 M | measured | r58-0111 |
| One review of seven enforcement pieces | 4 breaking, 13 not breaking | measured | t8-0116 |
| Second rounds in the web application | a second review broke or narrowed a fix again in 2 of 5 slices | observed; read from a document | lc4-0127 |
| The creep gate's log | 1,279 helper starts checked, 31 refused, 23 November to 8 December 2026 | counted today from `.claude/logs/creep-gate.jsonl` | this file |

Computed here from those: a review pays when (chance the unit holds a real fault) x (tokens a missed fault costs
later) is more than the review's tokens. At 10.6 M a review the break-even cost of a missed fault is 30 M tokens at a
35 % chance and 88 M at 12 %. Ten clean reviews in a row happen by chance 28 % of the time when the true rate is 12 %
(0.88^10) and 1.3 % of the time when it is 35 % (0.65^10), so "ten" is not a safe run length for every kind of work.

Not computable from what is recorded in one place: tokens per real fault by kind of work, and the review share of a
whole build. Step 1 of the plan is that count.

## 5. Idea by idea

Standing: **ahead** (the harness holds it more firmly), **level**, **behind** (they are ahead; in the plan),
**open** (needs a measurement), **not taken** (with the reason).

### Before a review: automatic checks
| # | Idea | From | In the harness | Standing |
|---|---|---|---|---|
| 1 | Checks that cost no model tokens run first (tests, a syntax check before a write, a crawler of screen states) | the site; sparetokens_ai | Every landing passes the check (r57-0415); hooks carry test files. Measured: 6 of the 7 faulty units were shown by running a stronger check, 1 by a model check (t7-0103) | ahead |
| 2 | Rules held as code outside the model's window, each with cases that must pass and near misses that must be refused | the site | The hooks and their test files; fixes land with a case that fails on the old code (r57-0164, t8-0116) | level |
| 3 | No edit to a file the model has not read; small patches, not rewrites; a rollback copy | the site | Comes with the edit tool the sessions use; git holds the earlier state | level |

### Is a review due?
| # | Idea | From | In the harness | Standing |
|---|---|---|---|---|
| 4 | The harness decides, not the agent: a hook reads the change and asks for a review on risky places (sign-in, payments, migrations, deletions, concurrency), on large changes, with depth by size and risk | Ok-Form1598, Simple-Bedroom5606, RE-call, Starks1293, sparetokens_ai; the site flags a file that changes by more than 40 % and wakes its debate only on a conflict | A written rule only (r57-0004); the enforcement table says no script makes the judgment. Reviews happen by his ruling, by a plan or by the agent's view | behind: step 2 |
| 5 | Two tiers: risky work is reviewed before code is written, the rest once at the end | Starks1293 | Plans and briefs are reviewed before a build (t9-0200); a unit is reviewed before anything is stacked on it, the rest at the end (r57-0417, a hypothesis used in the build) | level |
| 6 | Review every piece when work runs unattended | vpanyushenko | Ruled out as a blanket rule (r57-0063); his own figures are 3.9 rounds on average and 30 at worst | not taken |

### The review
| # | Idea | From | In the harness | Standing |
|---|---|---|---|---|
| 7 | The reviewer gets the change and the written requirement, never the author's reasoning | Simple-Bedroom5606 | A fresh context, none of the builders' conclusions (r58-0020, r58-0111) | level |
| 8 | Only faults that break a stated requirement; an aggressive brief makes a reviewer overstate | Simple-Bedroom5606, Ok-Form1598 | Breaking faults only; the rest listed (r57-0063, r57-0518) | level |
| 9 | Every finding comes with a reproduction (a failing test or a concrete input) | sparetokens_ai | Each finding shown by a run or by the code path and the input that reaches it (r58-0020). A convention of the brief: no script checks a verdict for it | level; made checkable in step 3 |
| 10 | One round | Simple-Bedroom5606 | The creep gate refuses a review of unchanged work, a panel, a review of a review and a third review (r57-0190); 31 refusals in 1,279 starts | ahead |
| 11 | A reviewer from a different provider, a different "school" | loxai; vpanyushenko reviews with another model family; Ok-Form1598 says a fresh context is enough now and a different harness goes further | The same family in a fresh context under a different brief. Blind reviewers of the same family did find real faults (7 of 20). Whether another family finds others is not measured here. Code may not leave the machine (rule 4). The literature note on coincident failures is in the record book, not read at source (x19-0494) | open: step 5 |
| 12 | Three passes at three temperatures | loxai | The sessions cannot set a temperature (nmkd says so in the thread). The site's own later page says raw temperature adds noise and uses separate roles instead. The same shape without temperature is the graph-of-thoughts method for designs (rule 10) | not taken |

### Acting on findings
| # | Idea | From | In the harness | Standing |
|---|---|---|---|---|
| 13 | A second agent checks each finding against the code before a person sees it | RE-call | Not done: no review of a review (r57-0063). The showing inside the finding does that job without a second model | not taken |
| 14 | The author tests the reviewer's claims before believing them | Ok-Form1598 | The stronger form: a fix lands with a test that fails on the old code (r57-0164, t8-0116), so a finding that is not real cannot be "fixed" | ahead |
| 15 | Grade findings and park the minor ones | vpanyushenko | Breaking or not; the rest become open items (r57-0518) | level |
| 16 | If the second round still finds something major, stop and reread the plan | Technical_Eye_2390 | The third review is refused; the refusal does not send the piece back to its plan. Counterexample to "no second round": lc4-0127 | behind: step 4 |
| 17 | Settle a disagreement with the test whose result would change belief most, first | the site | The yes or no form: run only what can change what is done next (r57-0004). No ordering | behind (small): step 3 |

### Learning from results
| # | Idea | From | In the harness | Standing |
|---|---|---|---|---|
| 18 | Log every finding (where, when, fixed or dismissed); stop reviewing places where the last ten reviews fixed nothing; add a reviewer where fixes keep coming; count findings raised against findings reproduced | Technical_Eye_2390, sparetokens_ai; the site turns a repeated friction into a rule and keeps a list of fragile places | Each review's result is a prose record. No table, and nothing reads it back | behind: steps 1 and 3 |
| 19 | Measure the reviewer itself with planted faults | the harness's own recorded idea (x19-0451, lc3-0414); nobody in the thread does it | Reviewers ran mutations on the tests (lc4-0116); the reviewer has never been measured | open: step 5 |

### Other things in the thread and on the site
| # | Idea | From | In the harness | Standing |
|---|---|---|---|---|
| 20 | Protect the yardstick: tests and benchmark locked while the builder works; flag a change that edits the test beside its code | the site; Ok-Form1598 | In one build: a hash list of protected files, changed only on his approval (tt2-0004, td2-0100). Not a general rule | behind (partly): step 4 |
| 21 | A review never starts itself; stop if the reviewer is not set up | the site, from a fault of its own | The creep gate and rule 7 | level |
| 22 | A lead agent with its own issue list | vpanyushenko (7 % of his spend) | A coordinating session under the orchestration rules; 21 % of tokens in the kit job (r58-0111). Not like for like: his share is by price, ours by tokens with cached reads | level |
| 23 | Do not wait for the person: build the recommended option, work on something else meanwhile; a build loop stops at a target or a loop limit | vpanyushenko; the site | Design questions are not asked at all (rule 7, r57-0001); caps stop a job | level |
| 24 | Screenshots before and after for screen work | vpanyushenko | Rule 8: the screen is built with real screenshots and shown to him early; his look is the review | level |
| 25 | Keep the context small: slices, folder summaries, a digest when the window fills past a line | the site | The window ceiling hook refuses calls past the session's line (t8-0107); hand-over to a fresh session; the context tree design | ahead |
| 26 | Memory: the raw log kept for good, digests on top, a withdrawn item kept and marked, new rules only after checks | the site | The append-only journal, the generated board, corrections as new records (rule 1, r57-0016) | level |
| 27 | Work routed to cheaper models by kind | the site; vpanyushenko | The tier routes, held by a hook (r57-0150) | level |
| 28 | Old rules re-examined on a schedule | the site | Rules are added and seldom retired; wrong refusals by the gates are noted by hand. Not in the plan: a count from the gates' logs would say whether it matters | open |
| 29 | A one-turn protocol and a compressed code style that the site says save most tokens | the site | Not comparable: a different kind of tool (a person picks the files for each turn); no method behind the figures; compressed code costs readers | not taken |

## 6. The plan

Five steps. Steps 2 to 4 are pieces of the kit's enforcement and act at landing, which every version of the kit has.
None is started.

**Step 1. The review ledger (reading only).** One table with a row for every review already on record: date, project,
kind of change (invariant-sensitive code, ordinary code, a plan or brief, experiment code, screen work), size, what
depended on it, tokens, findings raised, breaking, shown by a run, fixed, dismissed. Sources: the verdict files under
`research-tree/build/refute/` (30 or more), the replay that linked reviews to done claims for three projects (t7-0100
to t7-0103) and the token records. Output per kind of change: the hit rate, tokens per real fault, the share of
findings that were not breaking. Done when the table and those figures are records, with kinds that have too few rows
marked so. Tokens: extraction on Haiku (median 0.83 M a helper) and a Sonnet reader (1.8 M), basis hc1-0110; no review
is run. Not known: whether the other two projects' reviews can be sorted by kind without reading transcripts again.

**Step 2. A gate that says when a review is due.** Where the check already runs at landing, a script reads the change
and answers one of two: land on the check alone, or one blind review before anything is built on it. The creep gate's
refusals stay as they are. Inputs: the unit's kind (the tier routes already separate invariant-sensitive code), its
paths and size, whether it changed its own tests (step 4), how much work depends on it, and the ledger's hit rate for
that kind. Rule: review when hit rate x cost of a missed fault is more than the review's cost; the cost of a missed
fault is the work stacked on it (the reasoning of r57-0417). The form for "inspect everything, sample once it is
clean, go back to everything at the first fault" is solved in industrial quality control (Deming's all-or-none rule
for inspection at least total cost; Dodge's continuous sampling plans). Both are named here from memory: under rule 9
a textbook chapter on them is read at source before any number rests on them. The run length is computed from the hit
rate, not fixed at ten (section 4). Done when a replay over the recorded build shows it asks for a review on each of
the 7 units that were later contradicted and says how many of the other reviews it would have skipped. A replay on
the record, not a live trial. Counterexample kept in view: one faulty unit broke another unit's landed test (lc4-0117);
no list of risky paths would flag that, the whole suite at the joined head did.

**Step 3. Findings in a fixed form.** Each finding is a row: the place, what it says, what breaks, the command, test
or input that shows it (for a document: the source line that contradicts it), breaking or not. A script refuses a
verdict whose breaking finding has no showing, adds the rows to the ledger, marks a row fixed when the fix lands with
a test that failed before, and lists findings by whether their truth changes what is built next. Done when its tests
pass with the existing verdict files as input. Limit: a fault in a design has nothing to run; its showing is the
source line.

**Step 4. The yardstick lock and the stop rule.** While a unit is built, the tests named in its row are hash-listed,
as the session tool's build does with its protected list; a landing that removes or loosens one is flagged and makes a
review due; adding tests is free. When a second review of one piece still shows a breaking fault, the gate's line says
to go back to the piece's plan and records it; a third review stays refused. Done when test cases for both pass.

**Step 5. Measuring the reviewer (needs his word).** How many known faults does a blind reviewer of the same family
catch, and does a different brief, a higher effort or a different family catch others? Method: planted faults in
copies, from the mutation sets the build already has (lc4-0116), one thing changed at a time; the research tree's
design already sizes such a qualification (lc3-0414, to be read at its source first). It is an experiment (rule 3):
his word and a cap. The arm with a different family needs his decision as well: rule 4 keeps code on this machine, so
it is either his exception or a local model on the 12 GB card, which is a download named with source and size first.
Until it is measured the harness keeps blind reviewers of the same family.

Order: step 1 first, because it sets the numbers of step 2. Steps 3 and 4 are small and stand alone. Step 5 at any
time on his word.

## 7. Not taken, and why

- Review every piece (6): the cost the owner ruled out; the poster's own average is 3.9 rounds.
- Three temperatures (12): not possible in these sessions; its author's own later page moves away from raw temperature.
- A second agent to confirm the first one's findings (13): a review of a review; the showing in the finding is cheaper.
- The site's one-turn protocol, compressed code and its token-saving figures (29): another kind of tool, no method shown.
- A lighter "quick pass" tier for small changes (part of 4): not taken until the ledger shows a light pass finds
  anything. In the harness's records the faults were shown by running stronger checks, which is not light.
- Lint and types after every edit: tried here in replay, a null for one form (ld8-0118).

## 8. What was not tested or read

- Nothing was run. The plan's effect on tokens is not known until step 1 exists.
- The hit rates are from three bodies of work with different denominators (t7-0100); the web application's is per
  review, not per claim.
- The thread's figures and the site's figures are their authors' own and were not checked. Two comments are cut off.
- The literature notes on reviewers that fail together and on counting faults from overlapping inspections
  (x19-0494, x24-0402) were not read at their sources in this session, and neither were the two quality-control
  sources named in step 2. No decision rests on them yet.
- About 120 files of the site were not opened, and 16 were scanned by keyword only (section 3).
- A result on one repository is a result about one form on one repository: the review costs and hit rates above are
  this PC's projects and these review forms.
