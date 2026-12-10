# Kit v1, v2, v3 and the final design, set side by side on the seven measures (10 December 2026)

Step 5 of the kit's final-design round, on the brief `research-tree/build/briefs/KIT-FINAL-STEP5-COMPARE.md`. Written by
one analysing session (Opus). His words (`research-tree/build/KIT-FINAL-DESIGN-STATE.md` lines 9 to 16) outrank the
brief and this file: "compare pipeline v1, v2, v3 and the final pipeline, and see whether we're actually improving and
whether we're on pace and on the right path to getting the extreme gains we're looking for."

**What this comparison can and cannot say, first.** Only kit v1 has run. Kits v2 and v3 and the final design are
designs on paper; nothing of them was built, run, simulated or tried. So this file compares four sets of statements:
what v1 measured, and what each design derives from laws with assumed numbers. It cannot show that any design improves
any result, because no design has a result. Where it says "gained" or "lost" below, it means on paper: what a design
states, derives or leaves out. Nothing was built, run or fetched for this file. Every figure is quoted from a file
named beside it, or marked [mine] where it is this session's arithmetic on those figures.

How each statement is known: [measured] a figure from a run on this PC, as its file records it; [derived] a design's
law with numbers put in, as that design states it; [count] counted by a program over a design's own files, in this
session; [reading] this session's reading of a text, not counted; [mine] this session's arithmetic or inference.

---

## 1. What each of the four is, and its standing

**Kit v1** (`harness-kit/README.md`, `ORCHESTRATION.md`, `RULES.md`, `RESULTS.md`, `COVERAGE.md`; November 2026). A set of
rules, six hooks and five commands, all Rust programs, that hold ordinary Claude Code sessions to routes and limits:
each helper on the model its kind of job is routed to, token limits from measured costs, a window line with a
hand-over, several writers in their own copies landing one at a time through the tests, tests side by side through a
queue. **It does not run a job**: it governs sessions that do (v2's own section 16 says the same). Standing, from its
own README: built and tested on Windows; the JavaScript hooks it was ported from are in use in this repository; its
measured gains are on parts of the work on one machine (the test suite, the width of writers, the queue); "No record
measures a gain on tokens, time or quality from any hook"; the commands that run work (`kit-unit`, `kit-check`) were
never used on a real project.

**Kit v2** (`harness-kit-v2/ARCHITECTURE.md`, `README.md`; 2 December). The first design of how a job itself is run:
a map of the code, a gate that chooses one of three lanes, loader sessions that read every area ahead, planners by
levels that write the shared decisions ("joins") first, short worker sessions one per place that propose changes, a
program that checks, lands in batches on a moving line with registered reads, and three gates; the user's files change
once. Standing, its own words: "Nothing here is built. Nothing was run, simulated or tested." Diagnosed on 7 December
(`docs/program/KIT-V2-DIAGNOSIS-2026-12-07.md`) as carrying the fields' principles "flattened", with no sizes.

**Kit v3** (`docs/program/hypotheses/KIT-REDESIGN-HYPOTHESIS-2026-12-08.md`, byte copy at `harness-kit-v3/ARCHITECTURE.md`;
8 December). Fifteen decisions (D110 to D124). The worker becomes one model request with no tools that holds nothing;
a program cuts the job, one head writes a template of what places must agree on, all places of a generation are written
at once on a fixed snapshot, each change meets a counted row of looks, failures are thrown away and remade, accepted
changes are joined in any order through one whole check; floors per job; pace set at the active limit. Standing, its
own words: "Nothing here is built, run, simulated, tried or tested." A build plan was written and handed to the teammate
(`research-tree/build/KIT-V3-BUILD-STATE.md`, about 265 M tokens expected, cap asked 310 M); she has not been told to
start. The owner on 9 December: "v3 seems Even simpler than V2"; on 10 December: "V3 is not complete".

**The final design** (`harness-kit-final/README.md`, `ARCHITECTURE.md`; the record
`docs/program/hypotheses/KIT-FINAL-HYPOTHESIS-2026-12-10.md`; 10 December). Thirty decisions (D125 to D154) by seven
sessions of one model (a frame, five parts, a join). The same kind as v3 (D126 chooses "the modular way with workers
that hold nothing"), with every part written out: locating in two kinds of answer, a cut by a test of independence with
islands, a template of keyed entries, up to four cached levels per request computed per job, model and effort by kind
of place, a sum over kinds of cause for the looks with planted-fault proofs, a controller whose only state is a ledger,
a port in one host session, six lanes computed by a program, a standing store across jobs, the kit installed as one
unit, a report that cuts the gap to each floor into parts. Standing, its own words: "Nothing here is built, run,
simulated, tried or tested. Nothing after kit v1 has run." Not passed by the owner. "The join opened no source text."

---

## 2. The seven measures, one by one

A job size is needed to set derived figures side by side. The only size that two designs both use is **a job of 100
places** (v3 section 10, final section 10), so that is the size used below. "One line" means the same work done by one
writer in series.

### 2.1 Time taken

- **v1, measured.** Parts of work, not jobs, on this repository and this PC, mostly one trial (`RESULTS.md` section 1):
  the tree's test suite, 25 files, 596 s to 120.4 s with 8 files at once and the slowest file in 4 shards (about 5
  times; one set of runs); 8 at once without shards 264 s (one run); four heavy runs at once at 3.67 of a perfect 4;
  7 builders at once in place of 3 (width measured; the time saved estimated at "at most about 1 hour of 6.5"); helpers
  ran 1.8 at a time in one build, about 1.8 times shorter by the clock (computed from 990 helper-minutes in 547
  minutes). **Not measured:** the time of any job with v1 against a session without it; any gain in time from a hook.
- **v2, derived.** A bound only: with p sessions and s the share of the job on its longest chain, the speed against one
  line lies between 1/(1/p + s) and the smaller of p and 1/s. Its own words: "This is arithmetic of a bound, not a
  forecast." "No gain figure is given, because none can be derived." Every earlier figure ("3.6 to 4.8") withdrawn.
- **v3, derived.** The same law in Amdahl's form, 1/(s + (1 - s)/p). Illustration with assumed inputs (section 10): 100
  places, a fifth failing per wave, 70 s a wave, two minutes for the head, five for the whole check: about twelve
  minutes against about two hours for one line of 300 requests; s about 0.06 and "the bound about 17" (that is 1/s:
  p is left unbounded [mine]).
- **Final, derived.** The same law (section 3, section 10): with the genome field's two values of s, 0.005 and 0.06,
  3.9 and 3.4 at four at once, 40 and 13 at fifty. A job whose largest island holds a share h of the writing is at most
  1/h times faster. A generation is about the locating plus the head, the depth in requests and one whole check: 270 s
  for one generation and 690 s for three, with 30 s requests and an assumed 120 s check. New against v3: with four
  check slots, 60 s requests and 20 s rows, "the slots and not the writers set the pace from about 12 places on".
- **Set side by side on one set of assumptions [mine].** At s = 0.06: v2's own bounds give 3.2 to 4 at p = 4 and 12.5
  to 16.7 at p = 50; v3 gives 16.7 with p unbounded; the final gives 3.4 at p = 4 and 13 at p = 50. **The three designs
  derive the same ceiling from the same law; none has raised it.** What the final adds is that p on this PC is held near
  four by the check slots unless the checks are fast, which v1 measured (four heavy runs at once at 3.67 of 4). The final
  design's 270 s generation is its floor formula (the depth, not the width); by its own slot law a wave of 100 places
  with 20 s rows needs about 100 × 20 / 4 = 500 s of slot time [mine], so a 100-place job on this PC is slot-bound.
- **Not stated by any:** s for any real job; the time of one request for one place; the time of the vendor's session on
  the same job.

### 2.2 Throughput

- **v1, measured.** Width, not jobs per window: 7 builders at once in place of 3; 1.8 helpers at a time on average in one
  build; the app refuses the 21st helper (26 of 26 refusals at 20 running); two tree suites at once 1.58 times the
  throughput (one run); two card jobs side by side 1.67 times. Jobs per window: not measured.
- **v2, derived in words.** "Per job it follows time. Across jobs it is bounded by the plan's token windows: more jobs a
  week come only if tokens per job fall." No figure; tokens are "reported, not judged".
- **v3, derived in words.** Follows cost when the window is full and time when it is slack; jobs per window. No figure.
- **Final, derived.** Jobs per window at the job's charge. A 100-place job at 1.67 attempts and 15 K fresh-input
  equivalents a request is 2.5 M, "about 0.4 points of the weekly meter on Sonnet, 1.1 on Opus and 3.7 on Fable" (D145
  at line 3271, opened; section 10 gives 2.5 M to 6 M). By that arithmetic [mine] a full weekly window holds about 250,
  90 or 27 such jobs by model, at the lower charge. It rests on one fit of meter weights over one week, with output not
  separated from other fresh tokens.
- **Not stated by any:** how many jobs a week the owner's work brings; the charge per job of the vendor's session.

### 2.3 Efficiency (the floor, or what was planned, over what was spent)

- **v1, measured.** The one build against its plan: 907.7 M tokens against 397 M priced (2.3 times); a median Opus builder
  unit 32.3 M against 11.7 M planned (n = 16); builders spent 4 to 10 % of their time in tests. These are measurements of
  the work v1 was built from, not of v1 at work.
- **v2, derived in words.** "Work kept over work paid": the share of attempts, loaded sites and early starts used. No
  figure.
- **v3, derived as a definition.** Each measure over its floor, the floors computed per job (D122). No figure.
- **Final, derived as a definition.** The same, and the gap cut into parts that add up (copies, rework, looks and proofs,
  locating, the template, control; for time: slot waits, the slowest of a wave, serial steps, extra waves, waits at a
  line). No figure.
- **Not stated by any:** a floor computed for any real job.

### 2.4 Token count

- **v1, measured.** 97 % of tokens are re-reads of a window already there (two other repositories); a fresh helper
  carries 56 to 60 K before any work; a build root about 0.24 M a call; roles' medians (Opus builder unit 32.3 M; blind
  Opus refuter 10.6 M; research analyse 8.1 M, read 1.8 M); 296 helper cache lapses cost 46.2 M. One repository, one
  week to one build each.
- **v2, not stated.** "Not known which way the sum goes."
- **v3, derived.** Count per landed place: (1 + remakes) × [attempts × (prefix + place + answer) + looks]. Illustration:
  with a helper's measured load of 58 K, a list of 20 K, a place of 4 K, an answer of 2 K, 1.2 attempts, one look, a
  quarter remade, about 240 K per place; with a lean worker of 10 K, about 100 K. Its own conclusion: "the count falls by
  a small factor ... unless the fixed load per request is small."
- **Final, derived in words.** No growing window (D126, D133), so a worker sends its text once; shared levels raise the
  count (D135). No count per place is given; the figures given are charges (2.5).
- **Set side by side:** cannot be done for v2 (none stated) or the final (no count given). Between v3 and v1: v3's
  illustration takes v1's measured 58 K helper load as an input; the final's bare request is meant to remove it, and
  nobody has measured the load of a bare request.

### 2.5 Token cost (what the plan's meter charges)

- **v1, measured.** Per fresh token on the weekly meter against Opus: Sonnet 0.15 to 0.5, Haiku 0.15 to 0.8, Fable 2.7 to
  5.6; a cached re-read about 1 % (132 readings, one week). About 62 M tokens per meter point in the build (96 % Opus).
  The saving from routing by kind was not measured, nor whether the smaller model gives the same output.
- **v2, not stated.** Reported in tokens and as a share of the plan's windows.
- **v3, derived.** Per landed place, fresh place + answer + the look's fresh part, each times its model's weight, plus
  about 1 % of what is re-read: about 14 K fresh-equivalent tokens in the same illustration, times the writing model's
  weight. A place moved from the strongest model to the middle one "is charged 5 to 37 times less if it still passes".
- **Final, derived.** One request: 8 K to 10 K fresh-input equivalents if output weighs as input, 24 K to 26 K if it weighs
  five times (20 K of levels, 4 K tail, 4 K of thinking and answer). For 100 places in 10 groups the input side is about
  5 K to 7 K a place against 17 K for tailored text read fresh; output is 38 to 81 % of a place's charge. Effort:
  thinking of 2 K against 20 K is about fourfold on the whole place. A 100-place job 2.5 M to 6 M.
- **Set side by side [mine].** Both designs use one law: fresh tail plus output plus about a hundredth of the cached
  prefix. v3's 14 K is per landed place with tries and a look in it; the final's 8 K to 10 K is per request at output
  weight one, and its 15 K a request with 1.67 attempts gives about 25 K per landed place in its meter arithmetic. On the
  same inputs they agree to within the assumed output size. The final adds an unknown v3 left out: what output and
  thinking weigh on the meter, which moves the figure about threefold.
- **The only measured spend on work of this kind** is v1's build: a median of 32.3 M tokens per Opus builder unit,
  about half a weekly point at 62 M a point [mine]. It cannot be set beside the final's 1.1 Opus points for 100 places:
  a build unit's size in places was never counted, and that build ran on sessions, not on the designs' requests.
- **Not stated by any:** what the vendor's session charges per place on a coding job (the final: "no ratio is given").

### 2.6 Quality

- **v1, measured (of the work it governs, not of v1).** Done claims contradicted by a later check: 7 of 20 build units
  (35 %); 79 of 94 clinic reviews. A "done only after a passing check" rule would have caught about 1 of 92
  contradictions; a lint and type gate flagged 0 of 10 located defects (one Python project). No gain from a hook is
  measured.
- **v2, derived in words.** "Expected not lower at the hand-back. Between gates it is lower by design." No figure.
- **v3, derived.** A product law: the fault share of raw work times what each independent look misses. Illustration: a
  job of 100 places with 5 % of jobs allowed a fault needs at most 5 faults in 10,000 places; from a raw share of 0.2,
  three looks that each miss 1 in 10 meet it, or five that each miss 3 in 10.
- **Final, derived.** A sum over kinds of cause (D139, opened at lines 2280 to 2299): a look counts only against causes it
  is independent of. Illustration with assumed shares: the reading kind of fault, which no program tests, is 93 % of
  what lands, and one proved look by a model "leaves the sum 65 times above the target". So quality is decided by the
  template, the view and a check made from the request, which "in the one study cited was right for 44 % of cases".
- **Set side by side.** Same job size, same target (5 % of jobs, 100 places). The two laws differ: on v3's product law
  three good looks meet the target; on the final's sum law no number of looks of one sort moves the reading kind. **On
  paper this is a step backwards in the expected figure and a step forwards in honesty**: the final found that v3's law
  counted looks as independent of a cause they cannot see.
- **Not stated by any:** the raw fault share of one request; what any look misses; faults after the hand-back against
  the vendor's session.

### 2.7 Hallucinations

- **v1, measured (of the work it governs).** 84 of 183 helper DONE reports had no passing check after the last edit (46 %);
  a reviewer shown two versions of a report flagged 2 of 17 overstated claims against 4 of 17 (p 0.50, clinic only).
- **v2, derived in words.** Counted at the gates and after the hand-back; a program flags a new name near a valid one.
- **v3, derived by construction.** No tools, so only given text; a program checks every name against the map; the
  hand-back is printed from kept facts.
- **Final, derived by construction.** The same, sharpened: a made-up name is one not in the map, the given text or the
  edit; names refused at the form check per landed place and hand-back statements with no ledger line are counted. Floor:
  zero where a program can test them.
- **Not stated by any:** a rate for anything a program cannot test (a wrong statement of behaviour in correct names).

---

## 3. What each carries of the fields' machinery

"At strength" means the mechanism's law, its condition and its size came with it.

**Kit v1 [reading].** It predates the fifteen fields. Its research is software engineering and scheduling: six reports
named in its README (the shared check as a queue and merge queues; several writers, locks and version-checked writes;
the shape of the session tree; a refilling token allowance; finding the bottleneck; scheduling under several scarce
resources), each "checked by a refuter", and a decision rule whose numbers "are hypotheses". At least one law carried
whole with a measured size: the hand-over line W* = F + sqrt(2 R g), measured at 247 to 273 K. None of the fields of
the later rounds. Not counted; the reports were not opened here.

**Kit v2 [reading, the diagnosis's].** The diagnosis traced by reading (not by a script) the 32 principles of two
fields, genetics (E1 to E16) and chemistry (F1 to F16): "nearly all" appear in some form, two are declined outright,
and all are "flattened" into the form a session can do today; "the design uses one law, the scheduling bound, and
defers every size". The fields of code structure, agent systems and laboratory scheduling, and the session tree's nine
fields, were never traced. At strength: none, by the diagnosis's account. A word count found "replication, proofreading,
immune, recycle, purge, synthesis, reactor each zero times".

**Kit v3 [count, `STEP1-MAP.jsonl` and `STEP1-MAP.md`].** The unit is a mechanism row of the nineteen readers' accounts
of the fifteen fields: 876 rows that are not "NOT READ". A v3 decision traces 103 of them (12 %) to their field. Of the
103, the law is carried in 64, the condition in 30, the size in 22; **all three carried in 5** (recounted here by a
program); 21 have the law carried and neither condition nor size changed or dropped where the account gave one. 233
more rows resemble a v3 rule with no trace. Whole fields absent: laboratory scheduling, the database and seven of the
eight tree fields (0 traced each); the structure of code has no account at all.

**The final design [count, `design/BLOCKS.jsonl` with `transfer/INDEX.md`].** The unit is a block: thirteen carrying
sessions turned 3,601 account entries into 558 blocks (3,105 entries carried, 496 listed as not carried), each block
with nine lines, among them "Law carried", "Condition carried", "Size carried". The parts and the join gave each block a
state: **used 397 (71 %), weighed 122, waits 19, fails 17, outside 3** (counted here; equal to the record's 7.7). Of the
397 used, **246 have all three lines stated** in the index (first 70 characters not "none"); of those, 19 have a size
that is only the kit's own arithmetic, and 181 have a field size and a source the carrying session opened. 172 of the
558 rest on an account only (114 of them used); counted here and equal to the record's 7.7. What the file does not hold:
whether the decision that uses a block kept its law, condition and size. So 246 is an upper bound on "used at
strength", not a count of it.

**Reconciled as far as the files allow.** The two counts measure different things on different units. v3's count asks
whether a mechanism *reached the design* with its law, condition and size (the readers judged the decision's text);
the final's asks whether a block the design *says it used* had its three lines *in the transfer record*. A block holds
on average about 5.6 account entries [mine: 3,105 / 558], and the 876 rows were split by other readers again, so the
two denominators cannot be mapped one to one; no file links v3's 103 rows to blocks. What can be said: the share of
the fields' material the design takes up rose from about one in eight (v3, traced) to about seven in ten (final, used),
and the share of it that arrives with all three of law, condition and size rose from 5 of 876 (v3, judged at the
decision) to at most 246 of 558 (final, judged at the block). The second figure has not been checked at the decisions.

The lengths for the page: v1 none of the fields (a reading); v2 about 30 principles of 2 fields, none at strength (a
reading); v3 103 traced and 5 at strength of 876 (a count); final 397 used and at most 246 at strength of 558 (a count).

---

## 4. Are we improving?

**In results: not known.** No design after v1 has a measured figure. Nothing below is an improvement in results.

**v1 to v2.** Changed: from rules around sessions to a design for running a job (map, lanes, planners, short workers,
gates, the user's files changed once). Gained on paper: a job-level design at all; state kept on the work, not in
windows (the one reversal the diagnosis credits); safety of the user's files by construction. Lost: every figure (all
withdrawn, "no gain figure"); token cost set aside ("speed first"); none of the fields carried at strength; v1's
measured standing does not transfer, since v2 shares only its parts (copies, queue, token count, routes).

**v2 to v3.** Changed: the worker from a short session with tools to one request with no tools; planners by levels to a
program's cut and one head's template; a moving line with registered reads and notices to closed generations on a fixed
snapshot; reviewers "never a gate" to a counted row of looks with planted faults; idle-slot excess to variants sized by
the pass share; floors per job; one objective under limits with all seven measures (D110). Gained on paper: laws with
sizes (the scheduling bound with s, the product of misses, the break-even of a shared prefix, the cost per place), a
reason for every part, a token figure per place, a quality law. Lost or worse: memory across jobs thinned (v2's part 1
kept facts of earlier jobs; v3 keeps one sentence of it in D121); the structure-of-code reading behind its two hardest decisions was partial
by its own section 15; the fields used narrowly (103 of 876 traced); the owner found it "Even simpler than V2". Its
derived count gain is "a small factor".

**v3 to the final.** Changed: 15 decisions to 30; every block placed with a verdict; conditions sorted by who holds them;
the quality law from a product to a sum over kinds of cause; the time bound now names the check slots; locating, the
cut and the template written out; cached levels computed per job with a break-even count; effort per kind; a controller
with a ledger as its only state; enforcement by construction with planted faults proved at every job's start; six lanes
chosen by a program; a standing store across jobs (memory is back); the kit installed as one unit; a report that cuts
each gap into parts. Gained on paper: far more of the fields carried (2.3 above); each size with its premises; the
weaknesses named more sharply (the quality illustration, the slot limit, the output weight). Lost or worse: more to build
before the first job runs (30 decisions, 33 rules with carriers, 60 numbered measurements; v3's 15-decision build was
already costed at about 265 M tokens; the final's build is not costed in the files read); the derived quality picture
is worse (65 times over target with one look); the kind of architecture is v3's again, chosen after v3 had been read
(its own weakest point 12); the join opened no source and 172 blocks rest on accounts; the lanes, "the least designed
part", "may be most of the work".

**What stayed a weakness in all four.**
- No job has been timed or counted with any kit against the vendor's session as shipped. v1 measured parts; v2 to the
  final measured nothing.
- The quantities that decide the gain were never measured: s (the serial share) in v2 to the final; the pass share of
  one worker (v2's "switch", v3's and the final's one request); how alike attempts and looks fail.
- Platform facts read and never tried: v2's table is "not exercised" in every line; v3 read three and saw one once; the
  final has four decisions on facts read and never tried (shared cache between bare requests, how many run at once,
  whether a capped request writes, how old the meter's reading is).
- One repository, one PC, one person's work for every measured figure; one model family wrote every design and nobody
  outside it has checked any.
- The derived time ceiling: the same law, the same s, about the same figure in all three designs (2.1).

---

## 5. Are we on pace toward the extreme gains?

**What the final design's own bounds say, against v1's measured figures.**
- Time: at most 1/(s + (1 - s)/p) over one line. On this PC, where the check slots hold p near four, 3.4 to 3.9 times one
  line for s from 0.06 to 0.005; at fifty in flight 13 to 40 times. v1's best measured gain on a part of the work is
  about 5 times (the test suite in shards). **So on this machine the design's own ceiling is in the range of v1's best
  measured part, and the extreme range needs about fifty requests in flight with checks that do not bind.** Nobody has
  tried how many bare requests run at once, and the s values are the genome field's, not ours.
- Tokens: per place, about 8 K to 26 K fresh-input equivalents depending on what output weighs; a 100-place job 0.4 to 3.7
  weekly points by model. Against v1's measured spend this cannot be set like for like (2.5). The final's own floor
  defines "extreme" as near the floor for each measure, and gives no ratio to the vendor's session.
- Quality: by its own illustration, the target is not met by looks; it rests on the template and the view.

**Assumptions under those figures that nobody has measured**, in the order the record ranks them: the share of a job's
pairs of places a program proves independent, and the largest island (if most jobs are one island the design is its
lanes); whether bare requests share a cached prefix, and how many run at once; what each kind of token weighs, output
and thinking included; the pass share of one request per kind of place, and what each look misses; s; the time of one
request and its spread.

**The shortest list of measurements that would say whether the gains are real, in order** (from the record's section 11
and D154; each needs his word, named with source and size, by rule 3):
1. On copies of a few real repositories, programs only, no model and no tokens: the pairs of places of past changes a
   program proves independent, and the largest island (the record's 7 and 10). This alone gives 1/h, the ceiling on
   speed from the cut, and can end the design.
2. A first sitting of a few tens of requests, under a million tokens: whether one bare request reads a level another
   wrote (32), how many run at once (33), the weights (31). This gives p and the charge.
3. On real places: the pass share of one request by kind and model, with planted faults for what each look misses (40,
   42). This gives the quality and the remake load.
4. One job description at widths 1, 2, 4 and 8, each repeated (58). This gives s and the real time curve.
5. Paired with the vendor's session on held-out jobs, each at least twice. The only step that is a comparison.

Steps 1 and 2 need only parts of the build (the programs that need no model; the port and the request forms), by the
record's own order; the rest needs the whole pipeline.

**What result would end the design** (the record's section 11): most jobs are one island; the platform accepts single
requests only below what four sessions spend, in both forms of the worker; most places still need text after one
widening, or the template does not settle within three generations, or the charge per landed place is not below a
session's; s above a half on most jobs; more faults after the hand-back than the vendor's session leaves.

**Have four rounds moved the measured figures?** No. Every measured figure is v1's, from October and November. Three
designs in eight days (2, 8 and 10 December) have changed what is derived and how honestly it is stated; they have not
changed what is known. The derived time ceiling is the same in all three. On the pace of *knowing*, the work has
stood still since v1; the first two measurements above would move it, at no tokens and under a million tokens.

---

## 6. What this comparison cannot say

It compares designs and what each derives, and one kit that ran. **It cannot show an improvement in results**: no design
after v1 has run, and v1 itself measured parts of work, not whole jobs against the vendor's session. Every derived figure
here is a law with assumed inputs; changing the inputs moves it, and the inputs that matter most (s, the pass share, p,
the output weight) are unmeasured. The carrying counts count text in design files, not working machinery. A result on one
repository is a result about one form on one repository; nothing here rules out a family of methods.

Not tested by anything here: any job; any codebase other than this repository; any machine other than this PC; any
platform fact the designs rest on.
