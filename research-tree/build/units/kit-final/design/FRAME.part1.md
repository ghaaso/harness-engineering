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
