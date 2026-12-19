# The frame of the kit's final design (step 4 of the final-design round, session F)

Written 10 December 2026 by session F (Fable, effort max) on `research-tree/build/briefs/KIT-FINAL-STEP4-DESIGN.md`,
section 5. His words (section 1 below) outrank the brief and this file.

**Standing. Nothing here is built, run, simulated, tried or tested.** Nothing after kit v1 has run. Every size given
for the kit is a derivation from a law with numbers that are named, or an illustration with assumed inputs; none is a
result. The frame is closed: a part does not change it. A part that cannot keep one of its assumptions says so first
in its hand-back, and the join settles it.

**How each statement is known.**
- [opened] opened by this session at the place named. Texts are under `C:\Users\User\Documents\projects\research-runs\`.
- [search] the sentence itself, found by a search for its words at the line named; nothing around it was read.
- [account] taken from a block of the transfer directory or from an account. This session read the block and did not
  open the source. Where the block's carrier opened the place the block says so; for rule 9 it is still an account here.
- [bank] a rule of the designers' learning bank (the notes file, section 2), read by this session as the rule.
- [record] a file of this repository, opened by this session. [library] an entry of the record book, through the file
  that quotes it. [mine] this session's own inference or arithmetic.

Contents: 1 what he asked for, and the aim · 2 the method · 3 floors, quantities, words · 4 the mistakes this design
stays clear of · 5 the kinds of architecture, and the two decisions above the others (D125, D126) · 6 the graph of
decisions · 7 the cut into five parts · 8 the form of a decision · 9 what the frame did not read, and its weakest points

T = `research-tree/build/units/kit-final/transfer/`.

---

## 1. What he asked for, and the aim

His words, in the order he said them (the files hold them whole):
- 1 and 2 December (`research-tree/build/KIT-ARCH-CURRENT.md` section 4): a kit that finishes a job sooner than the
  vendor's session, on any person's codebase; not one architecture for everything but a pipeline whose nodes cover each
  other's weaknesses; the work had not reached "DNA processes, like running massively parallel, extremely fast, large
  scale"; "we might be limited by our way of looking at things" and "afraid of breaking things and be afraid to take
  risks that would actually produce revolutionary results in terms of both speed, throughput, and cost".
- 7 December, of kit v2 (`docs/program/KIT-V2-DIAGNOSIS-2026-12-07.md` section 0): "so generic and so simplistic",
  where it "should have been the complete opposite, with none of the cons and very extreme high level of pros that we
  could even have published".
- 7 December, his order (`research-tree/build/KIT-REDO-STATE.md`, "His words for this round"): "one Fable 5.2 Max
  session, start a new redesign with none of the mistakes that we had previously made, and actually do it properly this
  time and get those extreme results that are in those fields and be able to transfer them into results from our here
  fields".
- 10 December (`research-tree/build/KIT-FINAL-DESIGN-STATE.md` lines 9 to 16): "V3 is not complete and it's not a fully
  proper final pipeline with all of the resources that we wanted to use and incorporate, whether these resources were
  incorporated properly or not ... so that we can have the final design, the final pipeline"; then a comparison of v1,
  v2, v3 and the final design, "whether we're actually improving and ... on the right path to getting the extreme gains
  we're looking for".
- 9 December (the brief, section 1): no review rounds and no refuter; the whole pipeline is built, then run and tested
  backwards.

Read as. (1) The final design is v3's question asked again with everything the fields hold in hand: 558 blocks, where
v3 carried 103 of 876 mechanisms (section 4.2). (2) What made each field extreme (very many workers, cheap enough to
waste, independent of each other, working from a complete template, with known sizes) is made on the kit's side, each
with the field that works on it; a platform limit nobody has tried is written as not known. (3) A mechanism arrives
with its law, its condition and its size, or it has not arrived. (4) A size that only a run can give is listed as a
measurement with what it decides; it is not argued further on paper.

**The aim** (its full form is D125, section 5). The seven measures are judged together: throughput, efficiency, token
count, token cost, time taken, quality, hallucinations. Together means one objective, least elapsed time from the
request to a hand-back that meets the job's quality target, inside limits that are never traded (the person's files,
the job's share of the plan's meter, one writer per text), with every measure reported for every job against the floor
that job has for it. "Extreme" has a stated meaning: a measure is extreme when it is near its floor, and for each
measure the design says what stands between the two and whose limit that is (the problem's, the platform's, a choice).

---

## 2. The method, from the material, with its places

### 2.1 What was read for it

Read whole: the learning bank (`docs/program/hypotheses/KIT-ARCHITECTURE-2026-12-02.notes.md` sections 1 to 3: 98
rules with their places, and the method M0 to M9); the fourteen blocks carried from the bank (S3a-43 to S3a-56,
`T/CARRY-S3a.md` lines 1171 to 1506); the transfer record's method (`research-tree/build/units/kit-redo/TRANSFER.md`
section 1) and v3's (its section 2).

Opened at the source by this session:
- Bartha, "Analogy and Analogical Reasoning" (`kit-arch-2026-12-01\D\text\sep-analogy.txt`), lines 1245 to 1289, 1462 to 1518.
- The practitioners' page on abstraction (`kit-arch-2026-12-01\D\text\biomimicry-abstract.txt`), lines 52 to 81.
- Crilly and Cardoso on fixation (`kit-redo-2026-12-07\kit\D-learning\D9-crilly-cardoso-fixation\crilly-cardoso-2017.txt`),
  lines 128 to 141, 276 to 300, 668 to 745, 792 to 805.
- Boyd and Vandenberghe, section 5.6 (`kit-redo-2026-12-07\kit\D-learning\D10-boyd-convex-optimization\bv_cvxbook.txt`),
  lines 14470 to 14594.
- Åström and Murray, chapter 14 (`kit-redo-2026-12-07\kit\D-learning\D15-astrom-murray-fbs\fbs-limits_24Jul2020.txt`),
  lines 48 to 71, 282 to 290.
- Ulrich, Design (`kit-arch-2026-12-01\D\text\ulrich-design-2012.txt`), lines 1417 to 1442, 2527 to 2533, 2994 to 3003,
  3026 to 3032, 3036 to 3040, 3163 to 3166, 3696 to 3702.
- Heuer (`kit-arch-2026-12-01\D\text\heuer-pia.l.txt`), lines 4884 to 4894; line 6827 [search].

Not opened: every other text of the bank (the manufacturing course, the fault-tolerance chapter, the retrieval
chapter, the feedback chapters 1 and 2, the statistics sections, Sterman, the realist-synthesis training text, the NASA
sections, Gale, the SRE chapters, LLVM, and the queueing and line-optimisation texts behind S3a-43 to S3a-49). Their
rules are used as [bank] or [account] and are named so.

### 2.2 The transfer record's method, checked at its sources: kept

`TRANSFER.md` section 1.3 has nine parts. v3 kept them and added five (two kinds of carrying kept apart; floors first;
whole architectures side by side; the whole reviewed as stocks, flows and loops; the order of work as the device
against fixation). What the two say of their sources stands at the places opened:
- The connection inside the source field comes first and "determines which features of the source are critical";
  "there must be no critical disanalogy"; the test is whether "those critical features are known to lack analogues in
  the target domain" (Bartha, lines 1253 to 1262, 1284 to 1286) [opened].
- The strongest form: with Q a function of P1 to Pm and source and target agreeing on all of them, "we may validly
  infer that Q(T) = Q(S)" (1473 to 1479). Its limit: "we are not even aware of all relevant factors", and establishing
  such a rule "is at least as difficult as justifying the original analogical argument" (1499 to 1518) [opened].
- Restate a mechanism "without using biological terms but staying true to the science"; the result "is not a
  statement about your design or solution"; "Does it give you new insights or simply validate existing design
  approaches?"; a fuller statement holds lengths and counts "if that information is important" (the abstraction page,
  lines 62, 71, 78) [opened].
- Fixation is "a restricted exploration of the design space due to an unconscious bias resulting from prior
  experiences, knowledge or assumptions" (lines 280 to 282); its sources are prior solutions and "prior
  interpretations of the problem and prior methods" (295 to 297); it persisted "even when participants received
  instructions to avoid repeating particular features" (137 to 139); it is identified "as the repetition of features
  from a prior solution" (675 to 677); it sits at problem, goal, process or solution, at component or system level
  (797 to 801); and "persistence (which might be mistaken for fixation) can be important" (742 to 743) [opened].
- An inactive constraint "can be tightened or loosened a small amount without affecting the optimal value"; the
  multiplier "tells us how active the constraint is" (Boyd, lines 14574 to 14594); the global form gives "a lower
  bound on the perturbed optimal value, but no upper bound" (14495 to 14497) [opened].
- A designer "faced with a process with given sensors and actuators ... has limited freedom"; where they "are
  designed simultaneously" the designer "has significant freedom"; "co-design of the process and the controller"
  (Åström and Murray, lines 53 to 68); delays "should be avoided by proper design of the system's computing and
  communications architecture" (287 to 289) [opened].

The record's own step (a design's target is made, so a critical feature the kit lacks is a requirement on the kit
unless nobody can give it) is not in Bartha, as the record says itself; it is this programme's reading, supported from
the design side by the co-design passage. It is kept, with the record's last clause: a transfer that passes is worth
testing and nothing more.

### 2.3 The working method of this step, each part with its place

1. **The unit is the mechanism with its law**: under these conditions this arrangement gives this outcome of this size
   (bank A16 to A18; the abstraction page, line 78). A block is the map to it; the source is the ground (rule 9).
2. **Two kinds of carrying.** Where the field's law is arithmetic (a bound from a serial share, a product of misses,
   the cost of a prefix read n times, the load of a loop), the outcome follows in the kit once the law's premises are
   given to the kit; only the premises are in doubt, and they are measured. Where the field's figure is a measured
   case, the figure stays the field's and only the arrangement is carried, as worth testing (Bartha 1473 to 1479
   against 1499 to 1518) [opened].
3. **Each condition is sorted by who holds it**: the problem (it refutes), the platform (a number: read, measured
   here, not known, or not tried), or a choice (the design makes it hold). The design changes the kit's side before it
   writes a condition down as failing (Åström and Murray 53 to 68; diagnosis, cause 4).
4. **A size is a derivation and says so.** It names every untried fact it needs and is no surer than the least sure of
   them: "the least probable event in a scenario sets the upper limit on the probability of the scenario" (Heuer, line
   6827) [search]. A missing number is named with the measurement that gives it, by its number in
   `T/TRANSFER-FINAL.md` section 5 where it has one.
5. **Each limit is asked what it costs** (Boyd 14574 to 14594), as a question and not as a theorem: which limit binds
   this decision, and what a little more of it would buy. A field's strength is not carried where the limit it
   relieves does not bind here; the block is then `fails` or `outside` with that reason.
6. **One idea is put together across fields before it is weighed** (`TRANSFER.md` part 6; bank A22). The final groups
   and the 75 places of `T/TRANSFER-FINAL.md` section 4 are that putting together; a decision settles whole places.
7. **Alternatives are ranked by what speaks against them.** "The most probable hypothesis is usually the one with the
   least evidence against it, not the one with the most evidence for it" (Heuer, lines 4890 to 4893) [opened]. Every
   block that speaks against the chosen alternative is named in the decision.
8. **Decisions are taken in a hierarchy.** First the decision "that substantially reduces the complexity of the
   problem and that can be made with high reliability without committing to decisions for the remaining design
   variables"; "an arbitrary fixing of a design variable introduces the risk of having excluded an excellent design"
   (Ulrich, lines 1431 to 1435) [opened]. This is the ground for section 5 and for the graph of section 6.
9. **The design effort itself is cut the modular way.** The interfaces come first ("Requires the top-down creation of
   a global artifact architecture", Ulrich line 3166); the parts are then written side by side; the last step "is a
   checking activity. The tests are intended to detect unanticipated interactions among the components ... their
   resolution is usually localized to changes to one or two components" (2997 to 2999) [opened]. The frame is the
   first, the parts the second, the join the third. The named risk is "organizational barriers to architectural
   innovation" (3030 to 3031) [opened]: so a part that finds the frame wrong writes that first in its hand-back, and
   no part bends a mechanism to fit the frame.
10. **The check against the settled way of seeing is made by structure.** For each decision the requirement on the
    kit's side is written from the fields' laws before v3's block for that question is read again; every feature of
    the result that repeats v3, v2 or "a session as it is" is named with the law that puts it there; and the
    practitioners' question is asked of the result (Crilly and Cardoso 137 to 139, 675 to 677, 742 to 743; the
    abstraction page, line 71) [opened]. "Design spaces are rugged ... Better solutions are likely to be found in
    territory distant from the starting point" (Ulrich 3699 to 3701) [opened]: at least one alternative of every
    decision is a field's arrangement at full strength, not a form of v2 or v3.
11. **Every block ends with a verdict** (bank A11, M9: empty cells and odd cases are findings; every chart row is used,
    with where, or not used, with why). That is each part's block file.
12. **The whole is reviewed as a system by the join**, with the bank's rules as its sheet: stocks, flows, loops and
    delays first (P51 to P54); the regime of the line and where "the bottleneck" is defined at all (P21, P24); a join
    waits for its slowest input (P65); quantity and quality are designed together, and a persistent fault spoils all
    that is made until a check notices (P28); independence has to be put in on purpose (P45, P61); nothing runs only
    in an emergency (P49) [bank]. So each part states for its stage what it takes and gives, where work waits in front
    of it, and its table of faults: detected where, contained by which border, masked or reported, counted (P40 to
    P43) [bank].

### 2.4 The steps of one decision (for the parts)

(1) State the question and the places of `T/TRANSFER-FINAL.md` section 4 it settles. (2) Read whole the blocks that
bear on it; write each as context, mechanism, outcome, with law, condition and size. (3) Put like mechanisms together.
(4) For each, write what the kit's side would have to be for its condition to hold, and who holds that. (5) Write the
alternatives, each at its strength, v3's and v2's among them. (6) Rank by the evidence against; open the source at
every law, condition or size the choice leans on. (7) Derive the size in the kit; name what is missing. (8) Name the
binding limit and its price. (9) Make the fixation check. (10) Write what would refute the choice. Then the block file.

---

## 3. The floors, the kit's own quantities, and the words

### 3.1 The function and the floors

**The function** (kept from v3): from a request and a codebase at a fixed base, produce a change that meets the
request and breaks nothing a check can see, and hand it back; do only the work a correct change needs, each piece
once, all at once, and show it. **Four amounts describe a job** [mine, from v3]: U, the distinct text a model must read
to decide the change; W, the edits that must be written; the depth, the longest chain of decisions that truly need an
earlier decision's result; n, the number of places changed.

| measure | the floor any arrangement meets | corrected against v3 by |
|---|---|---|
| token count | U + W + the looks, each token once | |
| token cost (the charge on the plan's meter) | the union of the distinct text, each token fresh once for each model that reads it, plus W and the looks, each on the weakest model and effort that passes it | `T/TRANSFER-FINAL.md` 6.1 row 6: for text the floor is a count, not a cascade (a cached prefix is not used up by being read); a cascade by model strength exists only if each tier has a supply of its own; text shared across k models is written k times [account: S6b-1, S4b-8] |
| time taken | depth × one request-time + one whole check; bounded by 1/(s + (1 - s)/p) | s has a floor of its own: precise locating does not spread, and what stays central grows with the job [account: S1-14, S5a-9] |
| throughput | per job it follows time; across jobs it is the window over the charge per job | width is the smaller of a count limit and the token rate over what one worker spends a minute [account: S4b-7] |
| efficiency | the floor over what was spent, per measure | |
| quality | the fault share of raw work times what the looks let through | the product of the looks' miss shares is a floor reached only at a vanishing pace; the fuller form is a sum over kinds of cause; overlapping looks saturate; a look also refuses sound work [account: S6a-28, S6b-28, S8b-31, S8b-39; D139 opens them] |
| hallucinations | names and statements not found in the given text or in a run: zero where a program can test them | |

### 3.2 The kit's own quantities, each with how it is known

The numbering is `TRANSFER.md`'s (Q1 to Q14). Where `T/TRANSFER-FINAL.md` section 6 corrects a row, the correction is
applied here. `T/LISTS-b.md` holds further plain facts of the platform.

| # | quantity | value | how it is known |
|---|---|---|---|
| Q1 | workers at once | 20 subagents running in one session by default, settable to any positive whole number; at the limit a spawn fails and the error says not to retry; resumes and forks pass it; 3 layers deep by default. A workflow's fan-out: 16 agents at once (1 to 256), 4,096 items a call, 1,000 agents a run. Whether a bare completion counts against the 20, how many run at once and in a minute: stated on no page read | pages [account: S4b-7, S5b-38], not exercised. Seen here: nineteen and twenty helpers at once ran under one session in this round; the app refused a sixth working session started by a session [record: the two state files] |
| Q2 | the plan's meter | two windows (rolling five-hour, weekly) "shared across all models", and a limit per model family beside them (`kit-arch-2026-12-01\B\cc-docs\costs.md` line 235) [opened]; no size published; at the limit a thread waits and continues at the reset by default [account]. Measured in this round on sessions of many requests (mostly cached re-reads; his other use not excluded): 0.72 to 0.74 M Fable tokens a five-hour point, 1.7 to 1.76 M a Fable-week point; about 4 M Sonnet and 3 to 5.5 M Opus reader tokens a five-hour point | [record: `research-tree/build/KIT-FINAL-DESIGN-STATE.md`, the meter lines of steps 1 to 3] |
| Q3 | what each kind of token weighs | one week's fit here (132 timed readings, 16 to 20 November): per million fresh tokens Fable 1.48, Opus 0.43, Sonnet 0.16, Haiku 0.35 points of the all-models weekly meter; per million cache reads 0.0046. As ranges against Opus: Fable 2.7 to 5.6, Sonnet 0.15 to 0.51, Haiku 0.15 to 0.82; a cache read 0.1 to 3.3 % of a fresh Opus token. "Fresh" there is input, cache writes and output together: they are not separated. The Fable meter's weights are not separated at all (fresh 0 to 4.2 Fable points a million). The provider's list ratios (a five-minute write 1.25, a one-hour write 2, output 5, against input 1) fit the readings worse than this form | measured once [record: `research-tree/build/ROUTER.md` section 2, lines 86 to 131, opened]. The pages: a cached read draws usage, below the input rate; no ratio given [account]. Thinking is billed as output, "tens of thousands of tokens per request" by default, set by effort in five levels [account: S4b-17] |
| Q4 | the cache | by exact prefix up to a breakpoint; its life restarts at each use; five minutes for everything but a main conversation; a main conversation has one hour on a subscription inside included usage, else five minutes; both settable, the one-hour life with a dearer write; four breakpoints a request; a minimum length below which nothing is cached and no error returns (value on a page nobody read); "two requests share a cache only when their model, speed, and prefix match"; in the program "effectively scoped to one machine and directory" (`cc-docs\prompt-caching.md` lines 315 to 320) [opened] | the rest [account: S4b-8]. Measured here: main sessions wrote at one hour, helpers at five minutes [record: ROUTER.md line 127]; 296 helper lapses cost 46.2 M tokens (v3's row; not opened here) |
| Q5 | a request reads a prefix another wrote | by the pages: yes for a fork ("A fork repeats the conversation's last request, so the Claude API serves most of it from the prompt cache", `kit-redo-2026-12-07\kit\B-agents\cc-docs-extension\plugins_mods_api.md` line 94) [opened]; yes for parallel sessions in one directory (prompt-caching.md line 317) [opened]; yes for workflow helpers, held until the first response begins, 5,000 ms at most; no for a fresh subagent against its parent [account]. For two bare completions with one `system` text the rule of Q4 applies; not exercised | seen once here: a fork's first message read 128,000 to 142,000 tokens from the cache (three pairs; v3's row) |
| Q6 | tokens re-read per token taken in, sessions of many requests | 13 on Fable and 32 to 39 on Opus (reading sessions here); 34 to 42 tokens spent per token of text by this round's readers; others' coding runs 11 to 35; the page's own example 18.4 | [record; account: S3a-8, S4b-1] |
| Q7 | requests and tokens per landed place | not known | measurement 34 |
| Q8, Q9, Q10 | the pass share q and the fault share e0 of passing work; how alike attempts fail; what each look misses (m) | not known; shapes from others are in groups 3 and 4 | measurements 40, 41, 42 |
| Q11 | the machine | Ryzen 9 7900X, 31 GB; four heavy runs at once ran at 3.67 of a perfect 4 | measured by kit v1 (v3's row) |
| Q12 | s, the share of a job in steps every piece passes one at a time | not measured for any job; the field's own two values are about 0.5 % and about 6 % (section 5) | measurement 58 |
| Q13 | the time of one request for a place, and of one check | not known | measurement 36 |
| Q14 | one request with no conversation around it | exists: a program inside a session sends it; it holds "The `model` you pass", the caller's `system`, "One user message", project context "Not included", tools "None", and bills "to the user's plan" (plugins_mods_api.md lines 82 to 96) [opened]. Output 1,024 tokens unless set, up to 64,000; needs a session of version 2.1.287 or later to host the program; its rate and number at once are stated nowhere; a bare headless run does not use the plan's login [account: S4a-1, S4b-2, S4b-5] | not exercised |
| | the fixed load of one helper session before any work | 56,000 to 59,000 tokens | measured here [library hc1-0104, through v3] |

**Relations.** R1: a worker of n requests with a start S and a tokens added a step sends n S + a n(n - 1)/2 through
its window; a worker of one request sends its prefix, its place and its answer once. The platform says it of itself:
"Claude Code sends your full conversation with every request" (costs.md line 388) [opened]. R2: work per window is the
window over the charge per job. R3: width is a rate of tokens, not a count of sessions. R4 [account: S4b-8]: a prefix
P read by n requests, none further than the cache's life after the one before, is charged w P + (n - 1) r P.

**What follows for every part** [mine]. On this plan's one fit a cached read weighs a hundredth of a fresh token or
less. So the charge of a job is set by fresh text, cache writes and output (thinking with it), not by how often a
window is re-read; the count and the charge are two measures and move apart (a shared prefix raises the count and
lowers the charge). No part may argue from Q6 to the charge.

### 3.3 The words every part uses

| word | what it names |
|---|---|
| job, request, base | one piece of work from the person; the person's words; the codebase at one fixed snapshot |
| the map | the program-made graph of the code: nodes for symbols and files, typed edges (calls, uses, reads or writes of state, tests that reach, changed together) |
| place | the smallest unit of text one writer changes (D128 gives the rule) |
| reach | a place's write set (its own text) and read set (what it may read), each read marked proved or maybe |
| piece | one place, or an island; island: places a program cannot prove independent, written by one hand |
| the template | everything more than one place must agree on, written before the places; made of keyed entries |
| generation | one closed version of the template with the base it was written against; wave: one pass of writing and looks inside a generation |
| worker; head; look | one model request that writes a place; the model work that writes the template; one independent chance to reject an attempt (a program, a test, a model's request, the whole check) |
| area; prefix; tail | places that share one prefix; the text sent before a place's own, byte-equal for the area; the place's own text and what is added for it |
| attempt; variant; spare | one worker's answer for a place; one of several attempts made different on purpose; a passing attempt not chosen |
| need | a worker's answer that it cannot do the place from what it was given: a need for text, or a need for the template |
| the whole check | the codebase's own build and tests run on the assembled change |
| the record | every fact programs keep about a job; nothing in it is a model's account of itself |
| the controller; slot | the kit's deciding program; a place for one check on the machine |
| the meter; point; budget | the plan's windows and family limits; one per cent of a window; the job's share in points |
| lane | a path for work that does not go through the width |
| the four kinds of token | fresh input, written to the cache, read from the cache, output (answer and thinking) |

Symbols: n places; c pieces; p workers at once; s the serial share; q the pass share of first attempts (per kind and
model); e0 the fault share of work that passed; m a look's miss share; f the share failing a wave; M variants a place;
k places a request; P a prefix's length; w and r the weights of a cache write and a cache read against fresh input;
T_L the cache's life; tau the delay of the plan's reading.

---

## 4. The mistakes this design stays clear of

### 4.1 The diagnosis' eight causes (kit v2), and what guards against each here

| cause | guard in this step |
|---|---|
| 1 what was read was not what he named | the published, engineered systems and all fifteen fields are in the 558 blocks; each part reads its group files whole |
| 2 the fields were asked a software question | the frame is the job's floors and the kinds of architecture; no part is asked to relieve a named cap of an existing skeleton |
| 3 strength filed as an assumption that fails | method part 3: a condition is sorted by who holds it, and the kit's side is changed first |
| 4 a transfer rule that passes only what fits | section 2.2; a platform limit nobody tried is "not known", with how to try it |
| 5 nobody who designed had read | a block is a map; "Rests on" names the places the writer opened; what was not opened is marked [account] with what changes if it is wrong |
| 6 no sizes | the form of section 8: size in the field from the text, size in the kit as a derivation, the missing number with its measurement |
| 7 one measure of seven | D125 |
| 8 one pass, compiled into plain function words | the architecture document keeps, per part, the mechanism, its condition and its size (the brief, section 7); not avoided: every session of this step is the same model, and nobody outside it has checked anything |

### 4.2 What step 1's map showed about v3 (`research-tree/build/units/kit-final/STEP1-MAP.md`)

- Of 876 mechanisms in the accounts v3 carried 103 with a trace; 773 never reached it, 233 of them a likeness with no
  trace. Whole fields are absent: laboratory scheduling 50 of 50, the database 44 of 44, chromatin, the immune
  repertoire, the dentate gyrus and CA3, grid cells, hippocampus and cortex, the mushroom body.
- Where a mechanism was carried, its law came with it in 64 of 96 cases, its condition in 30 of 89, its size in 22 of
  55. **The condition is what was lost most.** A condition dropped is how a mechanism turns into its generic form.
- Group 9 (what a worker is given to see) is absent but for the tree code's shared list; the eleven competitions were
  each settled in a line, without the blocks now behind them.
- One session, one pass; the structure of code read in part, with D113 and D114 standing on it; twelve of its 56
  grounds are "not said" (assumptions, the bank, the record book).

### 4.3 This round's own

- Reading was priced at 29 tokens a token of text and cost 34 to 42; step 1 cost 39.7 M against 15 M; readers that
  made 40 to 60 calls at a full window broke every estimate; the cap went from 260 M to 435 M. A session of this step
  reads in one message, opens in batches and writes in few pieces.
- Nine readers were stopped by the platform's safety check and not retried: eight accounts are partial and their
  blocks count as account only (the brief, section 3).
- The carrying opened most places as one sentence in a window of about 330 characters ("by sentence, not by
  section"); 172 of 558 blocks rest on an account only; the head of step 3 opened three lines each of 88 blocks. So
  `T/TRANSFER-FINAL.md` is a map, and its section 3 is not a reading of the blocks.
- v3's own: its first write was refused three times by the form check; its window could not hold the texts on the
  structure of code. The traps of that check are in section 8.

### 4.4 What every part does about them

1. It opens the source before a choice leans on a law, a condition or a size, and writes the place.
2. It writes the condition of every mechanism it uses, with who holds it in the kit.
3. It gives no size without its derivation, and calls no derivation a result.
4. It places every block of its files (section 7.5).
5. It does not defer a field's arrangement as "dear" or "behind a count": a deferral names the measurement, what its
   result decides, and what is built meanwhile.
6. It gives no reason that rests only on his past jobs: the kit is for any person's codebase.
7. It names every feature that repeats v3 with the law that puts it there.
8. It writes a platform limit nobody has tried as not known, with how to try it.

---

## 5. The kinds of architecture, and the two decisions above the others

### 5.1 The kinds, side by side

Each kind is a class with its settable parts, described on the bank's sheet (M4) in short: what is fixed before the
run, where independence comes from, where work waits, what joins.

| | kind | strong at | what speaks against it | how that is known |
|---|---|---|---|---|
| a | one long session with tools (as shipped by the vendor) | coherence: one head holds everything; needs no cut; can look anything up | every request sends the whole conversation again; one line of requests; it checks its own work | the platform's own words (costs.md line 388) [opened] |
| b | a lead session with helper sessions, one per file or task, joined at the end; at hundreds of writers, planners over workers | uses what exists; reads widely | at 4 writers elapsed time ×2.29, charge ×4.26, turns ×3.71 for 6 points of pass [account: S3a-5]; a helper system "about 15× more tokens than chats" against 4× for one agent (the vendor's text, line 47) [search]; a helper for each of two coupled requirements spent 1.18 to 1.58 times one hand's tokens for an equal or lower pass [account: S3a-8]; at hundreds of writers a steady error rate is accepted inside a codebase the agents own [account: S5b-34] | blocks read whole; two sentences found by search |
| c | writer sessions on one workspace, their independence tested at the write (the versions read) or admitted before it (declared reach) | no plan needed before the work; nothing blocks until a conflict occurs | acceptance of writes fell from 81.2 % at 4 writers to 67.1 % at 8, and a refused write is paid work; "catches file-level conflicts but not semantic ones"; "once the manager can no longer partition the repository into disjoint units, additional engineers create contention faster than useful parallel work" (the paper, line 569) [search]; with declared reach held strictly all six measured pairs ran one after another | [account: S3a-1, S3a-2, S3a-6]; one sentence by search |
| d | **the modular way with workers that hold nothing**: programs hold state, order and checks; what several places must agree on is written first; each place is one model request on text a program prepared; what a program cannot prove independent stays in one hand | time, charge and accuracy move together on their main terms (D126) | a worker of one request cannot look anything up or run its own check; everything hangs on how often one request writes a place right, and on the share of a job a program can prove independent | D126 |
| e | whole-job attempts raced, the best chosen by the checks | the chance of one good result | as slow as one attempt at M times the tokens; the pass share of a whole job falls geometrically with its places, so the attempts needed grow with the job [mine] | arithmetic |
| f | the whole change written by one request that reads the whole codebase | no borders at all | writes in series at one model's speed; the whole codebase fresh on the strongest model; ends at the window | kept as the small case |
| g | a released description per kind of job, run by an engine (the laboratories' kind) | the plan is tested once and run many times; the description names no worker | needs jobs of a kind alike enough for one description to serve them; a coding job's places and borders differ per job | [account: S2-40, S6b-41] |

### 5.2 Why two decisions stand above the others

By method part 8 the first decisions are those that cut the space most and can be taken reliably without the rest.
Two are of that sort. The aim (D125) says what every other decision is weighed by. The kind of architecture (D126)
says what a worker is, where independence comes from and who orders the work; without it no part can say what a
"place", a "look" or a "start" is. Both are written here in the full form of section 8. Everything else is left to
the parts, including the platform's form of the unit (D133) and whether generations are closed by a barrier (D130).

### D125. The aim: one objective inside limits that are never traded; a budget for each job; every measure reported against its floor

**Depends on.** His words of 2 December ("speed, throughput, and cost" together) and of 7 and 10 December ("extreme
results", "extreme gains"); the seven measures of the repository's instructions; cause 7 of the diagnosis; Q2 and Q3
of section 3.2.

**Alternatives.** (a) Speed first, tokens reported and not judged (kit v2). (b) One weighted sum of the seven, the
weights asked of him. (c) A fixed target for every measure, all held at all times. (d) Least elapsed time per job
inside limits, a fixed order of what is given up, switched by which limit is active, a floor per measure (kit v3).
(e) Least charge per landed job, time left free. (f) The form of (d) with three changes: a budget in meter points for
each job, fixed before its width starts; the quality target set per job and never traded by the controller; every
measure reported for every job against that job's floor, the floors as corrected in section 3.1.

**Ruled out.** (a) by his words, and because across jobs throughput is the window over the charge per job (R2): cost
is throughput. (b) puts a design question to him, and the rate between a second and a token is not one number: a
limit that does not bind has no price and one that binds has one (Boyd, lines 14574 to 14594) [opened]. (c) cannot be
held; the control field keeps a priority list because not everything can be (the course, lines 353 to 358) [opened].
(e) wastes time whenever the window is slack, when a token costs nothing. (d) is kept in form and falls short in two
places. Its token limit was the plan's window line only, with no share for a job: one wide job can take a window,
since ten workers spend quota about ten times as fast as one [account: S4b-7] and 43 points in ten minutes were seen
here [record]. And its quality target was "no more faults than the vendor's session leaves on the same jobs": two
designs ten points apart near a pass share of 0.8 take about 120 jobs each to tell apart [mine: the standard error of
a difference of two shares, 0.32/n under the root, against 0.1 at the usual level; the block S5a-52 has the same
figure], so that target cannot be checked on a job. It stays the comparison of the last step of proof.

**Choice.** (f). Never given up: the person's files stay untouched until the whole check has passed on exactly that
result; the job's budget and the plan's lines on both windows and on the family limit; one writer per text. Not traded
while a job runs: the fault share per place that the job's quality target implies (the allowed share of faulty jobs
over the number of places); it changes only on the person's word, given before the job. The objective: least elapsed
time from the request to a hand-back that meets that target, inside the budget. Given up when a limit is active, in a
fixed order: optional spending first, then width. Each part marks every spending of its own as needed or optional;
the order among the optional ones is D144's, the budget's size and the set point are D145's, and neither is asked of
him. Reported for every job against its floor: elapsed time; tokens by the four kinds; the charge in points per
window and per model family; jobs per window at that charge; efficiency as floor over spent for each of these;
faults caught by each look and faults found after the hand-back; names not in the map or the given text, caught per
look, and statements of the hand-back with no kept fact behind them. The cost is never a held variable: it is an
outcome set against a floor.

**Why.** Mechanism 1, the priority list of plant-wide control: "P1: MV inequality constraints (can never be
violated) P2: CV inequality constraints (may sometimes be given up) P3: MV or CV equality constraints (may often be
given up) P4: Desired throughput (give up when reach bottleneck) P5: Self-optimizing variables (can be given up)";
"Pair a manipulated variable (MV) that is likely to saturate with a low-priority controlled variable (CV) (can be
given up)"; "Only neighboring switches need to be considered" (the course, lines 350 to 368) [opened]. Condition: the
active limits can be told while running. Its fuller method needs a steady-state model good enough to find them, which
the kit has not [account: S6b-19], so the kit holds constants and switches by readings. Size in its field: none is
carried; the course's cases are its own. In the kit [mine]: "speed and cost at once" is then not a weight. It is two
regimes with a switch. While the job's budget is slack a token has no price and optional spending buys time; when it
binds every token has a price in time and optional spending goes first. The width is what saturates, and it is paired
with what may be given up (time), so that no rule has to act when it does. Mechanism 2, the price of a limit: an
inactive constraint "can be tightened or loosened a small amount without affecting the optimal value", and for an
active one the multiplier "tells us how active the constraint is" (Boyd, lines 14574 to 14594) [opened]. Condition:
the text's results need strong duality and hold for small changes; none of that is shown for a job, so it is used as
a question. Mechanism 3, the meter: the windows are "shared across all models", a family limit stands beside them
(costs.md line 235) [opened], and a session "sends your full conversation with every request" (line 388) [opened]. A
job that runs wide spends at many times the rate a window sustains (R3), so the budget is a limit of every wide job
and not only of a full week. Mechanism 4, the floors: time has the bound 1/(s + (1 - s)/p), which one field met with
s of about half a per cent (D126); accuracy has the product of what independent looks miss as its floor. Neither is a
forecast for the kit. Missing: the size of a point in tokens of each kind (measurement 31); how late the plan's
reading is and whether a program can read it (35); s on real jobs (58).

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/chemistry/c3-thailand19-course5/text.squeezed.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/D-learning/D10-boyd-convex-optimization/bv_cvxbook.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/costs.md` ;
record: `research-tree/build/ROUTER.md` ; record: `research-tree/build/KIT-FINAL-DESIGN-STATE.md` ;
record: `docs/program/KIT-V2-DIAGNOSIS-2026-12-07.md` ; the blocks S6b-19, S4b-7 and S5a-52 as accounts: if S6b-19
is wrong about what the fuller method needs, the constants of D144 could be computed and not held; if S4b-7 is wrong
about the rate, the budget binds later and nothing else changes; assumption: a job's quality target can be stated as
an allowed share of faulty jobs and divided over its places.

**Refuted if.** The active limit cannot be told from the readings a program has (its own count per answer and the
plan's late reading); or a budget computed from the window makes most jobs wait, so that throughput is the plan's
and not the kit's; or the fault share per place that the target implies cannot be met by any row of looks at a
charge under the vendor's session's, so that quality is the binding limit on most codebases.

### D126. The kind of architecture: the modular way, with workers that hold nothing and islands in one hand

**Depends on.** D125; the one reversal kit v2 made (the state of the work is kept on the work); his ruling that the
pipeline is not one architecture for everything.

**Alternatives.** The seven kinds of section 5.1: (a) one long session with tools; (b) a lead with helper sessions;
(c) writer sessions on one workspace, tested at the write or admitted before it; (d) the modular way with workers
that hold nothing; (e) whole-job attempts raced; (f) one request for the whole change; (g) a released description per
kind of job.

**Ruled out.** (a) as the default: a worker of n requests sends n S + a n(n - 1)/2 through its window and works in
one line (R1; costs.md line 388) [opened]; kept as the lane for what cannot be cut. (b): where it was measured on
coding sessions it bought width with tokens and little time (4 writers: time ×2.29, charge ×4.26) because joining
stayed one at a time [account: S3a-5]; a helper system spends "about 15× more tokens than chats" against 4× for one
agent (line 47 of the vendor's text) [search], which by R2 is 3.75 times fewer jobs a window; its large form, planners
over hundreds of workers, kept what (d) also has (a worker with one task, its own copy and no talk) and dropped what
D125 holds (an accuracy per place), in a codebase the agents own: "When we required 100% correctness before every
single commit, it caused major serialization" and "The error rate remains small and constant" (the builder's text,
lines 164 to 166) [search]. (c): the version test refuses paid work and more of it with every writer, and sees files,
not meaning; "once the manager can no longer partition the repository into disjoint units, additional engineers
create contention faster than useful parallel work" (line 569) [search]: the bound on width is the cut, which (c)
does not make. Its two tests are kept inside (d) as guards (D131). (e): the pass share of a whole job is the product
of its places' shares, so the attempts needed grow with the job, where attempts per place do not [mine]. (f): the
limiting case of a small job. (g): a job's places and borders differ per job; what can be released once is the kit's
own stages and the forms between them, and that is where the field's arrangement goes (D151).

**Choice.** (d), as seven properties that every part takes as fixed.
1. *State on the work.* Programs keep every fact. A worker is one model request with no tools: it reads exactly what
   a program gave it and returns one answer in a fixed form (a change to its own place; a need for text; a need for
   the template). It holds nothing afterwards and can be lost or thrown away at the price of its tokens. Which of the
   platform's forms carries it is D133's.
2. *Independence before the write.* A program cuts the job and says of any two places "independent (proved)" or "may
   depend", never more. What more than one place must agree on is written first, as the template. Only then the width.
3. *Fixed inputs.* Every text a worker is given carries the version it had. No worker reads another worker's
   unaccepted change. Accepted changes reach later requests only through a program, at the points D130 sets.
4. *Islands.* Places that a program cannot prove independent, and that the template cannot make so, are one piece in
   one hand: one request where it fits, else one session. A job's width is at most its number of disjoint pieces. A
   job that is one island, a small job, and work whose worth is judgment go by the lanes (D132).
5. *A program is the centre.* No model's turn decides a start. Models are called for three kinds of work only:
   naming the places a request touches, writing what places must agree on, and writing or looking at one place.
6. *Proposals only.* What a model writes is a proposal that programs check, put together and land; the person's
   files change once, at the end (D125).
7. *No trained part.* Every part is a program or a hosted model as it is. A trained part would be a hypothesis of
   its own under the repository's rules 3 and 9; this design neither designs nor judges one, and the blocks on
   training and on a search over the harness's own form are placed by D153 with that reason.

**Why.** Mechanism 1, the modular way of making a thing. For a modular artifact "testing and refinement is a checking
activity. The tests are intended to detect unanticipated interactions among the components ... their resolution is
usually localized to changes to one or two components"; for an integral one it "is a tuning activity ... changes are
likely to be required to many components. Relatively more time will be spent in this phase"; the modular way
"Requires the top-down creation of a global artifact architecture"; "no single architecture is optimal in all cases";
"In most cases the system-level performance penalties of a modular architecture are dwarfed by the benefits of a
reduction in project management complexity", with software named (Ulrich, lines 2530 to 2531, 2997 to 3002, 3027 to
3029, 3166) [opened]. Condition: the interfaces can be fixed before the parts. Size in its field: none; it is a
design text. In the kit [mine]: the template is the change's own "global architecture", the whole check is the
"checking activity", and the text's rule that the kind is chosen function by function is property 4: modular where
independence is proved, one hand where it is not.

Mechanism 2, width from independence made before the work. One genome pipeline cut the same job three ways. By
natural units it stopped at their number. By intervals with three merges "These three lengthy single-threaded
processes counteract the savings ... average CPU utilization is less than 30%". By equal regions with fixed borders
"Nearly all inter-process dependencies in the workflow have been removed, including elimination of two major merge
points", scaling was "only limited by the need for a few synchronization points and the inherently serial steps", and
it "closely matches that predicted by Amdahl's law ... a speedup in excess of 13-fold between 8 and 192 cores", where
the two others reached "a maximal 3-fold plateau at 48 cores" (`churchill-2015`, lines 28, 48, 52, 53) [opened].
Law: speed against one line of the same work is 1/(s + (1 - s)/p). Size there, by that law [mine, checked]: 13-fold
from 8 to 192 gives s of about 0.5 %; a 3-fold ceiling over the 8-core run gives about 6 %. Condition: every piece's
inputs are fixed before it starts, and what spans pieces is taken out first (there an extra unit "strictly for reads
spanning subregions", line 49) [opened]. The genome has a coordinate that says what is near; code has none. That is
the problem's, so the kit makes the independence (the template) and proves what it can (mechanism 4). Size here, a
derivation with the field's two values and not ours: s = 0.005 gives 3.9 at p = 4 and 40 at p = 50; s = 0.06 gives
3.4 and 13. Missing: s on real jobs (measurement 58).

Mechanism 3, no talk between running pieces. "there is no direct communication between the processes running in
parallel, which is key to perfect scaling behaviour without bounds"; a master or direct communication gives
"sub-linear scaling behaviour, which normally worsens as more and more parallel running processes become involved"
(`virtualflow-2020`, lines 36, 59) [search]. On model sessions talk did not carry: a message counted only if read
before the first edit, and about a fifth were [account: S3a-10]; on this platform a message is read at the receiver's
next gap between tool calls, and a worker of one request has no gap [account: S4b-24]. Two workers on coupled text
with nothing settled passed 16 against one hand's 62 [account: S3a-8]: that is property 4, since one hand was the
best arrangement measured for a coupled pair.

Mechanism 4, what a program can say about independence. "Memory Disambiguation is Undecidable at Compile Time";
within its domain an analysis finds "No solution → No data dependence" or "Solution → there may be a dependence"
(the course's slides, `L9.txt` lines 209 to 233; the arrows are lost in the copy) [opened]. Condition: names that
resolve by syntax and types; broken for names built at run time, reflection, configuration and generated code
[account: S1-3]. In the kit: property 2's two answers, and property 4's rule that "may depend" means the same piece
or an order between pieces. Missing: the share of a job's pairs of places that a program proves independent
(measurement 7). The whole kind hangs on that share.

Mechanism 5, the unit exists on the platform. A program inside a session "can send its own requests to a model":
the request holds "The `model` you pass", the caller's `system`, "One user message, your `prompt`", project context
"Not included", tools "None", and it bills "to the user's plan" (`plugins_mods_api.md`, lines 82 to 96) [opened]. So
"a piece all of whose inputs are fixed before it starts" is a property of such a request and not a discipline.
Condition, the platform's: a session has to host the program; the rate and the number at once are stated nowhere and
were never tried (measurement 33). Size here [mine, an illustration with assumed inputs]: by R4 a place costs, in
fresh-input equivalents, w P/n_a + r P for the shared text over an area of n_a places, plus its own text, plus its
answer and thinking. With P = 20 K, n_a = 10, own text 4 K, w = 1.25 and r between 0.01 and 0.1 the input side is
6.7 K to 8.5 K. A helper session for the same place writes its fixed load of 56 K to 59 K before any work and then
what it reads. The input side then differs by about ten; the output side is the same unless thinking differs. It is
not the 13 to 39 of Q6: on this plan's fit a cached re-read weighs a hundredth or less (section 3.2).

What speaks against the choice, and where it is settled. A check of "done" in the worker's own hands took one
agent's pass from 62 to 98 on that check at three quarters of the tokens [account: S3a-9]; property 1 keeps the check
with the program, and D140 and D141 decide how its result reaches a remake. A funnel that prefers precision in what a
worker is given rests on the worker searching again; for one request that ground is broken [account: S5b-25], so D134
gives a view that over-reports and a need that widens it. From the request to the first places no program does it
alone [account: S1-22]: the first of property 5's three kinds of model work. Thinking is output and can be tens of
thousands of tokens a request [account: S4b-17]: D137 sets effort per kind of place.

What repeats v3, and the law that puts it there: the unit of one request (mechanisms 2, 3 and 5); the template first
(mechanism 1); a program as the centre (mechanism 3). What is new against v3: islands by a program's proof and the
bound on width they give; the kind stated apart from the platform's form; closure left open to D130; the laws of the
meter of section 3.2 in place of Q6.

**Rests on.** record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/D/text/ulrich-design-2012.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/churchill-2015/text-from-xml.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/virtualflow-2020/text-from-xml.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/C/t1-cs243/L9.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/kit/B-agents/cc-docs-extension/plugins_mods_api.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cc-docs/costs.md` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/storm/2605.20563.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/anth-research-system/multi-agent-research-system.txt` ;
record: `C:/Users/User/Documents/projects/research-runs/kit-arch-2026-12-01/B/cursor-selfdriving/self-driving-codebases.txt` ;
the blocks S3a-1, S3a-5, S3a-6, S3a-8, S3a-9, S3a-10, S1-3, S1-22, S4b-17, S4b-24, S5b-25 and S5b-34 as accounts: if
the measured figures on coupled pairs (S3a-8) are wrong, property 4 loses its measured support and stands on
mechanism 4 alone; if S3a-5 is wrong, kind (b) is ruled out by the token figures only; assumption: a place can be
written right from text a program prepared often enough to pay; assumption: a program proves enough pairs independent
for most jobs to have several pieces.

**Refuted if.** On the same real places the charge per landed place of one-request workers, all tries, looks and
the naming of places counted, is not below a session's; or most places still answer with a need after one widening;
or a program proves so few pairs independent that most jobs are one island (the kind is then (a) with a good view,
and the design is D134 to D138 and the lanes); or the template does not settle within three generations on most
jobs; or s is above a half on most jobs; or the platform accepts single requests only at a rate below what four
sessions spend.

---

## 6. The graph of decisions

Thirty decisions, D125 to D154. The two of section 5 are written. The other 28 are the parts'. "Places" are the rows
of `T/TRANSFER-FINAL.md` section 4; every one of the 75 has exactly one owner here, and the owner settles it or lists
it as a measurement. "Groups" are the final groups 1 to 24 of its section 2. Every decision depends on D125 and
D126; the column names what it depends on besides.

| id | part | the question it settles | depends on | feeds | replaces in v3 | groups | places |
|---|---|---|---|---|---|---|---|
| D125 | F | the aim | his words | all | D110 | 5, 6, 16 | |
| D126 | F | the kind of architecture | D125 | all | new as a block (v3 section 5; the kind in D111, D113, D124) | 1, 10, 18, 5, 14 | |
| D127 | P1 | locating: by what kind of answer, and by whom, the places a job touches are found before the work; how a missed place gets in | | D128, D134, D138, D150 | D114 | 11; 1, 9 (a) | 14, 71 |
| D128 | P1 | the test of independence and the cut: who draws the borders; what a place and a piece are; how many and how large; what stays in one hand | D127 | D129 to D132, D135, D139, D143, D144 | D113 (the cut) | 1, 10 | 11, 12, 63 |
| D129 | P1 | what spans borders: what is written first so that places agree; how a place gets its neighbour's side; a read whose last writer is in the same generation | D128 | D130, D131, D134, D135, D140, D149 | D113 (the template) | 1, 10 | 13, 64 |
| D130 | P1 | when the plan is made: generations and their closure; work found while working; a barrier or none; the order of release | D128, D129 | D131, D136, D143, D144, D146, D147 | D113 (closed generations) | 13; 1, 2 | 3, 15 |
| D131 | P1 | joining: when a writer's given texts are tested; how accepted places are put together; how the fault of a join is found; a stale piece | D128 to D130, D139 | D142, D148, D149 | D118 | 10; 1, 3 | 6, 47, 61 |
| D132 | P1 | the lanes: which jobs and pieces do not go through the width, what is done there, how wide a kind of job is run | D128 | D144, D152 | D124 | 1, 10 | |
| D133 | P2 | the unit's form on the platform: which form carries a worker, the head and a look; what each starts from; a chain of steps on one place | | D134 to D137, D141, D142, D145, D146, D148 | D111 | 18; 1, 4, 6, 7 | 25, 26, 27 |
| D134 | P2 | the view: what a worker is given out of what may matter, by which rule; who opens what is missing; where accuracy is bought, a wider view or more attempts | D127, D129, D133 | D135, D141 | D112, D114 (their content) | 9 (a), 9 (d) | 17, 18, 19, 40 |
| D135 | P2 | the tree of shared text: its shape, levels and fan-out; a shared view or one per place; what a place shares its prefix with; where what many places need is put | D128, D129, D133, D134 | D136, D137, D142, D144 | D112 | 24, 6, 9 (d) | 20, 21, 22, 23 |
| D136 | P2 | what is prepared ahead and what is kept warm | D130, D135 | D144, D147 | D114 (licences in excess), D112 (no list in excess) | 9 (b), 2, 6 | 2 |
| D137 | P2 | the model and effort for each place, look and head; the job's floors computed before the writing | D135, D139, D141 | D144, D145, D153 | D122 | 6 | 50 |
| D138 | P2 | the map's upkeep after a landing; how a large store is addressed; what is remembered across jobs, how an entry grows, what is gone over in idle time, when a stored rule acts in place of a planning request | D127, D131 | D127, D150 | new (one sentence of D121; D124 left the tree as it is) | 24 (a), 9 (c), 9 (e), 9 (f) | 24, 69, 72 to 75 |
| D139 | P3 | the count of looks: how many, how sized, what a layer is worth, their order, how they are handed out, what the whole check reads | D128, D131 | D140 to D142, D144, D153 | D116 | 3 | 38, 39, 43, 44 |
| D140 | P3 | a look by a model, and the piece's own check: whether a model's look is a layer and what makes it independent; whether the writer sees its check | D133, D139 | D141, D153 | D116 (the model look) | 3 | 10, 41 |
| D141 | P3 | a place that fails: how many tries; discard or mend; what a remake is given; where the pressure of selection comes from; what a worker hands back when it cannot do the place | D133, D139, D140 | D142, D144, D147, D149 | D116 (two tries), D119 (the loop) | 3, 7 | 4, 34, 46 |
| D142 | P3 | variants: how many, how made different, on one prefix or several, at once or in turn; which passing attempt is kept; passing losers | D133, D135, D139, D141 | D131, D144, D150 | D117 | 4 | 1, 30 to 33 |
| D143 | P3 | what one request carries, and the pace of a round: one place or several; where a pass ends; conversion per pass; one piece first or the whole width; a steady error rate or the needed accuracy per place; starting on what is not yet checked | D128, D130, D133, D139 | D135, D144, D147 | D119 (the size of a piece), D120 (the small first wave) | 7; 3, 2, 24 (c) | 5, 7, 42, 45, 57, 58 |
| D144 | P4 | the controller: its form; what is held constant; where the rate is set; what is fixed in the redo loop; the first move under overload; the order of giving up; how capacity is shared between areas | D130, D136, D139 to D143 | D145 to D147, D153 | D120, D110 (the order of giving up) | 5 | 8, 9, 36, 54, 55, 56 |
| D145 | P4 | the meter: the job's budget and the set point under a late reading; the two windows and the family limit; where tokens are counted; what is done at the plan's limit | D133, D137, D144 | D153 | D120 (the set-back) | 5 | 59 |
| D146 | P4 | the centre and the hand-out: the form of the deciding program on the platform; how it waits; order among ready work; which side holds the buffer; one pool or partitions; the claim; the ledger's speed | D130, D133 | D147 to D149, D151 | D120 (one program) | 5, 19 | 16, 49, 51, 52, 53, 60, 65 |
| D147 | P4 | the slow place and spare capacity: the reserve and its lap; what spare capacity is spent on; a lost worker's place | D130, D133, D141, D143, D144 | D153 | D115 | 2; 8 | 35, 37 |
| D148 | P4 | enforcement: where each rule of the kit is held and by what carrier; what a gate sees and which way it fails; how writes are kept off the person's files; a missing permission; running with nobody at the keyboard | D131, D133, D146 | D149, D151 | new (v3 names what is never given up and no carrier) | 15, 19; 10 | 62, 66, 67, 68 |
| D149 | P5 | the kept record: what it must hold to be sufficient and how fine; what crosses from one generation or worker to the next, and what comes back | D127 to D148 | D150, D153 | D121 | 8 | 29 |
| D150 | P5 | reuse and invalidation: the key of a stored result; what is redone after a change and where the redoing stops; reuse against variety | D127, D131, D138, D142, D149 | D153 | D121 (its sentence on reuse) | 12; 9 (c) | 48 |
| D151 | P5 | the fixed forms: the job's description apart from its running; one written form between the kit's parts; what the unit of installation holds | D127 to D148 | D154 | new | 14, 20 | |
| D152 | P5 | the life of a holder: the head, an island's session or a lane's session whose window has filled, worn or gone idle; the platform's own hand-overs | D129, D132, D149 | D153 | new (v2's hand-over; v3 had no session to hand over) | 23, 8 | 28 |
| D153 | P5 | measuring: the instrument; where each number is read; the read table and its correction; how a gain is judged; where formulas stop and a running model takes over; how the kit's settings change from its own results (no search over its form, no trained part: D126) | D127 to D152 | D154 | D122 (the report against floors) | 16, 17, 21, 22 | 70 |
| D154 | P5 | the order of proof, and what ends the design or one decision | all | | D123 | the measurements of section 5 | |

v3's decisions, each with what replaces it: D110 → D125, D144, D145. D111 → D126, D133. D112 → D134, D135, D136.
D113 → D126, D128, D129, D130. D114 → D127, D134, D136. D115 → D147. D116 → D139, D140, D141. D117 → D142. D118 →
D131. D119 → D141, D143. D120 → D143 to D146. D121 → D138, D149, D150. D122 → D137, D153. D123 → D154. D124 → D126,
D132. New with no forerunner in v3: D138, D148, D151, D152.

Every id of this table gets a block; none is dropped or merged. A part that needs a further decision takes an id
from its reserve and names it in its hand-back: P1 D155 to D159, P2 D160 to D164, P3 D165 to D169, P4 D170 to D174,
P5 D175 to D179.

---

## 7. The cut

### 7.1 The five parts and their files

Bytes are `wc -c` over T on 10 December. Each of the 29 group files is in exactly one part.

| part | its matter | decisions | group files (bytes) | bytes | blocks | wave |
|---|---|---|---|---|---|---|
| P1 | the job made into independent work | D127 to D132 | `GROUP-01.md` (218,476); `GROUP-10.md` (73,352); `GROUP-new-locating.md` (57,090); `GROUP-new-when-the-plan-is-made.md` (15,519) | 364,437 | 120 | 1 |
| P2 | the worker, the text it is given, the models | D133 to D138 | `GROUP-09.md` (205,283); `GROUP-06.md` (103,186); `GROUP-new-the-platform-s-forms-of-a-worker.md` (22,484); `GROUP-new-the-tree-s-own-shape-and-upkeep.md` (25,474); `GROUP-new-the-shape-and-sizes-of-a-supply-tree.md` (17,688) | 374,115 | 115 | 1 |
| P3 | accuracy, variants and the loop | D139 to D143 | `GROUP-03.md` (153,835); `GROUP-04.md` (114,609); `GROUP-07.md` (87,315); `GROUP-new-batched-work-through-levels.md` (6,617) | 362,376 | 123 | 1 |
| P4 | control, pace, the reserve, enforcement | D144 to D148 | `GROUP-05.md` (219,467); `GROUP-02.md` (64,249); `GROUP-new-enforcement-by-the-platform.md` (27,946); `GROUP-new-enforcement-outside-the-model.md` (16,699); `GROUP-new-running-unattended.md` (7,416) | 335,777 | 111 | 1 |
| P5 | the record, reuse, the forms, measuring, the proof | D149 to D154 | `GROUP-08.md` (135,754); `GROUP-new-measuring-the-result.md` (42,215); `GROUP-new-invalidation-and-reuse.md` (22,267); `GROUP-new-the-life-of-a-working-part.md` (11,237); `GROUP-new-one-narrow-interface-between-the-parts.md` (9,362); `GROUP-new-search-over-the-harness-s-own-design.md` (9,015); `GROUP-new-the-job-s-description-kept-apart-from-its-running.md` (8,809); `GROUP-new-the-read-table-as-a-measurement.md` (8,609); `GROUP-new-packaging-the-kit-as-one-unit.md` (6,174); `GROUP-new-selection-turned-into-training.md` (5,729); `GROUP-new-how-the-kit-s-sizes-are-computed.md` (1,605) | 260,776 | 89 | 2 |
| all | | 28 and the frame's 2 | 29 files | 1,697,481 | 558 | |

A group file runs at about 2.7 bytes a token (measured on 135 KB of extracted blocks in this session), so 370 KB is
about 135 K tokens of window before any source is opened.

### 7.2 Blocks that lie in another part's file

A block lies in the file of the first group its Group line names. Where a decision leans on a block of another
part's file, the deciding part reads that block whole, by id (a search for `### <id>.` in the file T/INDEX.md names),
and opens its source like any other. The lists below are from `T/TRANSFER-FINAL.md` sections 2.4, 3 and 4; a part
adds to its list by searching the fourth column of `T/INDEX.md` for its groups.

| decision | blocks to read by id in other parts' files |
|---|---|
| D127 | S5a-14, S3b-41, S3b-45, S8b-9, S8b-11, S8b-15 (GROUP-09); S1-25 (GROUP-02); S1-26 (GROUP-03); S5b-25 (GROUP-04) |
| D128 | S1-41 (GROUP-07); S7-15 (measuring); S8a-19, S8a-21 (GROUP-09) |
| D129 | S7-28 (the tree's shape); S8a-19, S4a-14 (GROUP-09); S5b-37 (GROUP-08) |
| D130 | S6a-3, S1-25, S3a-27 (GROUP-02); S5a-29, S3b-20, S5b-16 (GROUP-08) |
| D131 | S1-19, S1-46 (GROUP-03); S5b-8 (GROUP-04); S1-33 (GROUP-05); S1-38 (invalidation) |
| D132 | S4b-6 (forms of a worker); S5b-30 (GROUP-04) |
| D133 | S4a-1, S5a-6, S5a-7, S5a-8 (GROUP-01); S4a-2 (GROUP-04); S3b-29, S4a-10, S5a-21 (GROUP-07); S2-33, S5a-20, S5a-22, S5a-37 (GROUP-08); S3b-43 (GROUP-10); S2-10 (GROUP-02) |
| D134 | S1-11, S1-12, S1-31, S5a-47 (locating); S5a-11, S7-14 (GROUP-01); S5b-25 (GROUP-04); S7-16 (GROUP-03) |
| D135 | S3b-12, S3b-16, S5a-2 (GROUP-01); S7-19 (batched work) |
| D136 | S6a-8, S2-10, S2-12, S4b-15, S3b-11, S8a-14 (GROUP-02); S2-22, S4b-9 (GROUP-05) |
| D137 | S4b-7, S2-25 (GROUP-05); S2-31 (GROUP-07); S5b-22 (GROUP-03); S5b-31 (GROUP-01) |
| D138 | S7-19 (batched work); S8b-33 (GROUP-04); S8b-28 (GROUP-08); S5b-14 (locating) |
| D139 | S4a-24, S4a-25 (enforcement by the platform); S6a-11, S6a-13 (GROUP-01); S6a-12 (GROUP-02); S7-17 (measuring) |
| D140 | S5a-54 (measuring); S6a-9 is its own |
| D141 | S3a-37 (search over the harness); S5b-13 (invalidation) |
| D142 | S3a-33 (GROUP-02); S4b-3 (forms of a worker); S3b-6, S3b-51 (GROUP-01); S3b-38 (GROUP-08) |
| D143 | S3a-32, S3a-33, S3a-35 (GROUP-02); S6b-15 (GROUP-05); S6b-39 (GROUP-08); S5b-34 (GROUP-10) |
| D144 | S3a-43, S3a-45, S6b-11 (GROUP-07) |
| D145 | S4a-7, S4b-38 (measuring) |
| D146 | S2-36 (GROUP-08); S5b-35 (GROUP-10); S5a-10, S7-14 (GROUP-01); S5b-38 (GROUP-06) |
| D147 | S2-34, S5a-18, S5a-20, S5a-22, S3b-20 (GROUP-08); S5a-10 (GROUP-01) |
| D148 | S4a-18, S4a-28, S4b-22 (GROUP-10); S6a-9 (GROUP-03); S3b-55, S5a-43 (GROUP-08); S4a-16 (GROUP-09) |
| D149 | S5a-3, S5a-40 (GROUP-01); S3b-29 (GROUP-07) |
| D150 | S2-28, S7-30, S8b-7 (GROUP-06); S8b-13, S8b-16 (GROUP-09); S1-4, S1-29, S1-36 (GROUP-01); S5b-27 (GROUP-04) |
| D151 | S3b-5, S5a-11 (GROUP-01); S3b-26 (GROUP-05) |
| D153 | S3b-14, S6b-18, S6b-27 (GROUP-05); S6b-5, S7-10 (GROUP-06); S6b-35, S3b-54 (GROUP-03); S5a-4, S5a-9, S6b-8 (GROUP-01); S3b-53 (GROUP-07) |

### 7.3 The lines that cross from one part to another

For each: what the one may assume of the other, as a value, a range or a rule, and what is handed over. A size that
hangs on a quantity of section 3.2 is given by every part as a formula in that quantity, with illustrations at the
values named in L3.

| line | from → to | what may be assumed | what is handed over |
|---|---|---|---|
| L1 | F → all | the seven properties of D126; the limits and the objective of D125 | |
| L2 | F → all | the words and symbols of section 3.3; a part needing a new word defines it in its hand-back | |
| L3 | F → all | r between 0.001 and 0.1, illustrations at 0.01 and 0.1; w between 1 and 2, illustrations at 1.25; output at 1 to 5 times input, illustrations at 5, thinking counted in it; T_L five minutes for every form but a main conversation; p as a symbol, illustrations at 4, 16 and 64; one request's time as a symbol, illustrations at 30 s and 90 s; four check slots; a helper session's fixed load 56 K to 59 K; a model's weight against Opus per fresh token: Fable 2.7 to 5.6, Sonnet 0.15 to 0.51 | |
| L4 | P1 → P2, P3, P4, P5 | a job after the cut is n places (1 to several hundred; illustrations at 10 and 100) in c disjoint pieces; a place's own text is 0.1 K to 8 K tokens; every place has a kind from a closed list, a reach, and its entries of the template; the share of places lying in islands is not known: sizes are given at 0 %, 25 % and 100 % | the cutting rule; the list of kinds; what makes an island; measurements 6, 7, 10 |
| L5 | P1 → P2 | the template is text of 0.2 K to 20 K tokens, made of keyed entries, each naming the places it bears on; it is fixed inside a generation; a job has 1 to 3 generations, and one that needs more leaves the width by a rule of D132 | the form of an entry; who writes it and from what |
| L6 | P1 → P2 | the read set of a place is a superset where names resolve by syntax and types, and each read is marked proved or maybe; naming the places of a request takes model requests of the same form as a worker's (one per candidate or per area), 1 to 50 candidates per place finally changed | the map's node and edge kinds; the form of the naming request's question and answer |
| L7 | P2 → P1 | the map is true for the base at the start of every generation and does not change inside one (D138); a need for text is answered by D134 inside the generation and costs the place one more wave; a need for the template goes to D130 | the rule that widens a view; the share of places expected to need widening, as a symbol |
| L8 | P1 → P3 | every place has checks of form a program runs (it parses; every name exists in the map; nothing outside its own text changes; the template is kept); a build or type check exists or not per codebase; the tests that reach a place number 0 or more, and the share of places with none is not known: P3 counts its row for both cases; the whole check runs once per generation and its time is the codebase's own | the list of form checks; how the tests that reach a place are found |
| L9 | P3 → P1 | a place may have 0 to M - 1 spares; at a failed whole check D131 names the place at fault, a spare is put in before anything is written again, and D142 says which spare | the rule that picks a spare; the miss share of the whole check as a look, as a symbol |
| L10 | P1 ↔ P3 | inside a generation independent places have no order; a generation ends when every place is accepted, finally refused or held as a need; D143 may start a place of the next generation early only on template entries D130 has declared final | D130: which entries are final and when; D143: the rule of the early start and its cost |
| L11 | P2 → P3, P4 | one worker request is charged, in fresh-input equivalents of its model, w P + t + 5 o for the first request of an area inside T_L and r P + t + 5 o for each later one; P is 2 K to 60 K (illustrations at 20 K); the tail t (own text, entries, what a remake is given) 0.3 K to 12 K; the answer 0.1 K to 8 K; thinking set by effort, size not known | the effort rule; P per level of the tree; the prefix's order |
| L12 | P3 → P2 | a request carries k places of one area, k = 1 unless D143 says otherwise; P2 gives its sizes as a function of k; a look or a variant may ask for a second prefix of an area, written apart (charged w P once more per T_L, and once more per further model); a look's view never holds the writer's reasoning | k and its rule; which looks and variants want their own prefix; what a look may and may not be given |
| L13 | P2 ↔ P3 | place 40 is D134's: P3 hands it the law of what M attempts gain (never above 1/q) and the split of misses into those that belong to the view and those that do not; P2 hands back misses against the width of the view | the two curves, as formulas |
| L14 | P2 → P3 | the model and effort of a kind of place are D137's; P3 may assume a weaker and a stronger model exist for any place, that a second model for a look costs its own prefix, and that q, f and m are per kind and model | the rule that assigns; what it needs measured (40, 42) |
| L15 | P3 → P4 | the writers and the looks carry 1/(1 - f) times the places (illustrations at f = 0.1, 0.3, 0.5); M is 1 to 5 per kind and 1 where q is near 1; tries are 1 to 3; a place has 2 to 6 looks, of which the programs take slots and no tokens; each optional spending has a switch per area that the controller can set, and its price in tokens and its gain in time are given as formulas | the list of optional spendings, each with its switch; the loads as formulas |
| L16 | P2 → P4 | an area in work has to be read at least once per T_L or its prefix is written again; D136 says for each area whether an idle gap is bridged by a read or left to lapse (the break-even is in the block S4b-8); areas in work at once number 1 to 40 | the keep-warm rule; P per area |
| L17 | P4 → P1, P2, P3 | a start is made within a second of its inputs being ready while no limit is active; the controller knows the job's own spend exactly, per answer, and the plan's reading only late; the job has a budget in points before its width starts; when a limit is active the optional spendings go first, in D144's order; a place is fired once per generation and an answer of an older generation is refused by its tag; a late place gets a second start by D147 | the order of giving up; the lap's rule; the budget's rule |
| L18 | P1 → P4 | a generation has a start (template closed, base fixed) and an end (L10); what was found while working is held or let in at the points D130 declares; the controller does not judge it | the declared points; what the controller does at each |
| L19 | P4 → P1 | no worker can write the person's files (D126, property 6) and D148 gives that rule its carrier; D131 may assume accepted changes are applied by a program to a copy, and that the person's files change once | the carrier; what it does not see |
| L20 | P1, P2, P3 → P4 | each part names in its hand-back every rule of its own that has to hold without a model's goodwill (for example: an edit changes no name the template does not list); D148 gives each a carrier and a direction of failure | the rules, one line each |
| L21 | P1 to P4 → P5 | D149 keeps every request and answer whole with its four token counts, model, effort, generation and the keys of the texts it was given; programs write the record, models never | from each part: the facts its decisions need kept; the form its stage takes and gives; its measurements by number; what result would end each of its decisions |
| L22 | P2 ↔ P5 | D138 is what is remembered as knowledge across jobs and the upkeep of the map; D150 is the reuse of a stored result by its key and what a change makes stale; the key carries the variant's number, and reuse stands for passed results only | D138: the kinds of entry; D150: the key |
| L23 | P1 ↔ P5 | D132 says which work goes to a session; D152 says how such a session, and the head, lives and ends | D132: the lanes and who holds each |

### 7.4 The two waves, and what the waiting part reads

Wave 1: P1, P2, P3 and P4, at once. Each stands on the frame and on the lines of 7.3 alone; none reads another's
file of decisions. Wave 2: P5, after all four. It reads `PART-1-HANDBACK.md` to `PART-4-HANDBACK.md` whole, and of
each `PART-<k>.md` the **Choice.** and **Refuted if.** paragraphs of every decision. D149, D151, D153 and D154 are
written from those; D150 and D152 could be written without them and wait only because they are P5's.

### 7.5 The block file of a part

One line for every block of the part's own group files, as the brief has it. Three rules besides. (1) A block whose
matter is another part's decision (7.2) gets the state `weighed`, that decision's id, and a note that begins "for
P<k>:" and gives the block's law, condition and size in one line, with whether its condition holds in the kit by this
part's reading. The deciding part lists in its hand-back the blocks of other files it used; the join sets those to
`used`. (2) `outside` is for a matter the kit does not decide: by D126, property 7, the blocks on training
(S5a-35, S5b-24) and on a search over the harness's own form (S3a-37, S3a-39, S3a-41) are `outside`, with the
repository's rules 3 and 9 as the reason, unless D153 finds a use that is neither a trained part nor a sweep. (3) A
block that comes from one of the eight partial accounts counts as account only, and a `used` on it says what changes
if the account is wrong.

---

## 8. The form of a decision

What the form check reads (`tools/check-hypothesis.mjs`, which calls `.claude/hooks/hypothesis-gate.mjs`; read by
this session at its lines 40 to 43 and 93 to 150):
- A decision is a block that starts with a heading `### D<number>. Title` (the pattern is `^### ([DM])(\d+)\.`: a
  number, a full stop, no letter after the number) and ends at the next line that starts with one to three `#`. So
  no heading stands inside a block.
- Seven labelled paragraphs, each label at the start of a line, in this order: `**Depends on.**`,
  `**Alternatives.**`, `**Ruled out.**`, `**Choice.**`, `**Why.**`, `**Rests on.**`, `**Refuted if.**`. None empty.
- `**Rests on.**` holds at least one reference of an allowed kind: `record: <path>` (the file must exist; a path
  inside the repository from its root, or a whole path such as `C:/Users/...` with forward slashes and no blanks),
  `assumption`, or `count first: <what>`.
- Anywhere in the file, the word "record" followed by a colon is read as a path and refused if the next word is not
  a file that exists. Keep it out of prose.
- Anywhere in the file, a capital N or a capital D followed by one blank and a digit is read as an entry of the
  learning files for trained models and refused if absent. Write ids without a blank (D131) and keep such pairs out
  of prose and tables.
- The record itself needs a `## ` heading holding "graph of decisions" before the first block, one holding
  "Consistency across the decisions" after the last, and in its first 40 lines the line "Not reached by a graph of
  thoughts: ..." (the join's work; the traps are in the memory note the brief names).

A part writes its decisions in exactly this form, so that the join can put them into the record by a command.

What each paragraph holds here:
- **Depends on.** The decisions it rests on, the lines of 7.3 it assumes, and the places of section 4 of the
  transfer record it settles.
- **Alternatives.** Each a mechanism or an arrangement at its strength, with its strong and weak sides for our use.
  v3's choice and v2's are among them. At least one is a field's arrangement that neither had.
- **Ruled out.** Each rejected alternative with the place, the record or the count that rules it out. An
  alternative that only a measurement can rule out is not ruled out: it is kept as the other branch, with the
  measurement.
- **Choice.** What is fixed, what is a parameter that a measurement sets, and what is optional spending (D125).
- **Why.** For every mechanism the choice rests on: its law; the condition it holds under, and who holds that
  condition in the kit (the problem, the platform, a choice); its size in its own field, from the text, with the
  place; its size in the kit as a derivation from the law with our numbers, marked as mine and never called a
  result; each missing number with the measurement that gives it. Then what speaks against the choice, and what
  repeats v3 with the law that puts it there.
- **Rests on.** The places this session opened, as `record:` paths; then the blocks taken as accounts, each with what
  would change if it were wrong; then the assumptions.
- **Refuted if.** The results that would end the choice, each one a thing a run can show.

---

## 9. What the frame did not read, and its weakest points

**Not read.** No group file whole: the frame read 59 blocks (22 whole, 37 at their kit, law, condition, size and
opened lines), chosen for D125 and D126, and the fourteen blocks of the learning bank. The graph, the 75 owners and
the lists of 7.2 rest on `T/TRANSFER-FINAL.md`, which is a map made from three lines each of 88 blocks; a part that
finds a block in the wrong decision says so. Not opened: `harness-kit-v2/ARCHITECTURE.md`; the accounts; the library;
`docs/program/learning/` (no decision of the frame designs or judges a trained model); `T/LISTS-a.md`, `LISTS-c.md`,
`LISTS-d.md`, `LISTS-e.md`, `PREAMBLES.md`; the carrying sessions' hand-backs other than S3a's. Of the texts behind
D125 and D126, eight sentences were found by search and nothing around them was read (marked [search]); the figures
of the studies on model sessions are taken from blocks (marked [account]).

**Weakest points.**
1. D126 is v3's kind again. The check of method part 10 was made after v3 had been read, not before; what it
   yields is the law behind each repeated feature, not proof that no better kind lies further off.
2. The whole kind hangs on two shares nobody has measured: how often one request writes a place right, and how
   much of a job a program proves independent. With the second small, most of the design is the lanes.
3. The lines of 7.3 give ranges that no measurement stands behind (a place's size, a prefix's size, the number of
   generations, the looks per place). They are there so that four parts can be written at once; a part that finds
   one too narrow says so, and the join settles it.
4. The cut puts the view (P2) and the looks (P3) in different hands, and they meet at place 40 and at what a look
   is given. L12 and L13 are thin there.
5. P1 and P2 are at the top of what one window holds (364 K and 374 K bytes of group files, with 120 and 115 blocks
   and six decisions each). If one of them ends at its window line, its successor starts from its hand-back.
6. One session of the same model as every session before it; nobody outside it has read this.

---

## 10. Each part's lines at a glance (an index to 7.3; it adds nothing)

| part | waits for | may assume (lines) | hands over (lines) |
|---|---|---|---|
| P1 | nothing | L1, L2, L3, L7, L9, L10, L17, L19, L23 | L4, L5, L6, L8, L10, L18, L20, L21, L23 |
| P2 | nothing | L1, L2, L3, L4, L5, L6, L12, L13, L17, L22 | L7, L11, L13, L14, L16, L20, L21, L22 |
| P3 | nothing | L1, L2, L3, L4, L8, L10, L11, L13, L14, L17 | L9, L10, L12, L13, L15, L20, L21 |
| P4 | nothing | L1, L2, L3, L4, L11, L15, L16, L18, L20 | L17, L19, L21 |
| P5 | P1, P2, P3 and P4 (7.4) | L1, L2, L3, L4, L21, L22, L23, and the four hand-backs | to the join only: the record's fields, the forms, the measurements in their order |

A part's hand-back gives, for every line it hands over, the value, range or rule it settled on, under the line's
number, so that the join can set it beside what the other side assumed.
