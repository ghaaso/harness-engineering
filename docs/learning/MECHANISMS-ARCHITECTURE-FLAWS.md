# How a flaw of architecture is told from a fault of a rule or of the building, how its cause is established, and how it is repaired and not worked around

Compiled 11 December 2026 by session c4442c64 (kind analyse, Fable) from teaching material it read itself, for the
brief `research-tree/build/briefs/KIT-ARCHITECTURE-FLAWS-2026-12-11.md`. The lens is the owner's: what a mechanism
can and cannot do, with the counterexample; no "X beat Y". Marks: [quoted] with its source; [bank] an entry of the
rule bank of 2 December (`docs/program/hypotheses/KIT-ARCHITECTURE-2026-12-02.notes.md`, section 2), read in full
here; [mine] this session's reasoning. The notes hold no opinion on the kit; the diagnosis is in the hypothesis.

## Sources, and how far each was read

Texts are under `C:/Users/User/Documents/projects/research-runs/kit-architecture-flaws-2026-12-11/`, each in its own
folder (`*.clean.txt` is the text as read). Sizes and addresses are in the state file.

| short name | source | what it is | read |
|---|---|---|---|
| ATAM | Kazman, Klein, Clements, "ATAM: Method for Architecture Evaluation", CMU/SEI-2000-TR-004 | the Software Engineering Institute's own handbook of its method for judging an architecture against quality requirements | sections 1 to 7 whole (purpose, concepts, characterisations, scenarios, styles, outputs); not read: section 8 on (the steps in detail, the phases, the worked example, the appendices) |
| SUH | Suh, "Axiomatic Design: Advances and Applications", chapter 1 (the MIT course text of 2.882, version of 3 December 1996) | the textbook chapter on the design axioms | 1.7.1 to 1.7.6 whole (domains, definitions, the Independence Axiom, the design matrix, the two decoupling cases, decomposition) and 1.8 to the corollaries whole; not read: 1.1 to 1.6 (history), 1.7.7 to 1.7.10 (the Information Axiom in detail) |
| GAR | Garlan, Allen, Ockerbloom, "Architectural Mismatch, or Why it's hard to build systems out of existing parts" (1995) | an experience report by teachers of software architecture, used as course reading | whole |
| MEA | Meadows, "Leverage Points: Places to Intervene in a System" (1999) | the essay by the system-dynamics textbook author | whole (the bank's P22 had it as a supplement; here it is read as a taxonomy of levels) |
| KIM | Kim, "Systems Archetypes I: Diagnosing Systemic Issues and Designing High-Leverage Interventions" (a teaching reprint) | the standard teaching text on recurring system structures | "Archetypes at a glance" whole, and the articles on drifting goals, fixes that fail, and shifting the burden whole; not read: the other five articles |
| MUD | Foote and Yoder, "Big Ball of Mud" (1999) | a pattern text on how architectures erode and are rebuilt | the overview of the seven patterns, "Sweeping it under the rug" and "Reconstruction" whole; not read: the other five patterns |
| TRZ | WIPO, "Tool 13: TRIZ" (2024), and Alfano, "Separation Principles as an Early Exposure to TRIZ-Based Ideation in Engineering Design" (University of Michigan, a teaching poster) | a public teaching tool and a first-year teaching note on design contradictions | both whole. Thin: they give the idea and the procedure, not the theory behind it |
| LAM | Lampson, "Hints and Principles for Computer System Design" (short version, 2019) | a teaching paper by a system designer | section 1 whole (goals, techniques, the table of oppositions); not read: sections 2 to 6 |
| SAL | Saltzer, "Incommensurate Scaling", discussion note for MIT 6.033 | a teacher's note of one page | whole. The chapter it points at (chapter 1 of the textbook) is not open and was not read |
| bank | the rule bank of 2 December: 72 rules on how a pipeline is engineered and 26 on analysing mixed-field material | prior work of this repository | sections 1 to 3 whole |

Fetched and not read (kept out of the window): the IEEE list of software design flaws; Lampson's sections 2 to 6;
MIT ESD.33 lecture 6. Not reachable: Parnas on decomposition; Smith and Williams on performance assessment of
architectures (the authors' site did not answer); the paper on orthogonal defect classification (refused the fetch).

**Why the scope fits.** The task has four parts: tell the kinds of flaw apart; establish a cause; repair at the
level of the cause; recognise a workaround. Architecture evaluation (ATAM) covers the first two for software;
design theory (SUH, TRZ) covers coupling and contradictions, which are the brief's third and fourth; system
dynamics (MEA, KIM) covers the levels of intervention and the marks of a fix that treats a symptom; GAR and SAL
cover assumptions that fail; MUD covers decay and rebuilding. Together they are wider than one pipeline that does
coding jobs. What is thin is said in section 7.

---

## 1. The vocabulary: what the disciplines call the things

**1.1 Fault, error, failure.** A fault is a defect that may lie latent, an error a wrong value while it is active,
a failure a part not doing its job at its interface; "the failure of a subsystem is a fault from the point of view
of the larger subsystem that contains it" [bank P40]. So what is seen (a failure) is never itself the cause.

**1.2 Architecture.** Three things: the arrangement of functions, the mapping of functions to components, and the
interfaces between components; two components are coupled when a useful change to one forces a change to the other
[bank P64]. An architectural style is "a set of constraints on an architecture--constraints on component types and
their interactions" [quoted, ATAM 6]. Architectural decisions "have the most far-reaching consequences and are the
most difficult to change after a system has been implemented" [quoted, ATAM 1].

**1.3 What an evaluation records (ATAM 1.1, 7.1, 7.2).**
- A *sensitivity point*: a property of one or more components "that is critical for achieving a particular quality
  attribute response".
- A *tradeoff point*: "a property that affects more than one attribute and is a sensitivity point for more than one
  attribute"; these are "the most critical decisions that one can make in an architecture".
- A *risk*: a "potentially problematic" architectural decision, or one not made, or one "whose consequences are not
  fully understood".
- A *non-risk*: a good decision that relies "on assumptions that are frequently implicit"; "for a non-risk to remain
  a non-risk the assumptions must not change".

**1.4 Requirement, parameter, matrix (SUH 1.7).** Functional requirements (FRs) are "what we want to achieve",
stated "in a solution neutral environment"; design parameters (DPs) are "how we choose to satisfy" them. The design
matrix says which DP affects which FR. Diagonal: *uncoupled*, each FR met by one DP. Triangular: *decoupled*, the
FRs can be met independently "if and only if the DPs are changed in a proper sequence". Anything else: *coupled*.
"When the number of DPs is less than that of FRs, the design is always coupled." The Independence Axiom is about
functions, not parts: a can of three pieces meets twelve independent requirements.

**1.5 Levels at which a system can be changed (MEA), weakest first.** Numbers and parameters; sizes of buffers; the
structure of stocks and flows; the lengths of delays; the strength of correcting loops; the gain of reinforcing
loops; the structure of information flows (who knows what, when); the rules (incentives, constraints); the power to
change the structure; the goals; the paradigm the goals come from. On the lowest: "Probably 90, no 95, no 99 percent
of our attention goes to parameters, but there's not a lot of leverage in them" [quoted]. On the layout: "The only
way to fix a system that is laid out wrong is to rebuild it, if you can" [quoted].

**1.6 Mismatch (GAR 4).** "Each component makes assumptions about the structure of the environment in which it is
to operate. Most if not all of these assumptions are implicit" [quoted]. Four families: about the nature of the
components (what they stand on, who holds control, what the data is), about the connectors (the pattern of
interaction, the data passed), about the global structure, and about the construction process.

**1.7 Symptomatic and fundamental (KIM).** A symptomatic solution relieves the symptom quickly; a fundamental one
acts on the source and takes time. *Fixes that fail*: the fix relieves the symptom and its unintended consequence
brings the symptom back. *Shifting the burden*: the symptomatic solution "divert[s] attention away from the real or
fundamental source of the problem" and makes the fundamental solution less viable over time. *Drifting goals*: a
gap between goal and state is closed by lowering the goal, which "immediately closes the gap, whereas corrective
actions usually take time".

**1.8 Contradiction (TRZ).** A design conflict in which "improving performance on one specification inhibits or
contradicts the ability to improve performance on the other" [quoted, WIPO]. The method's second step is to
"identify a contradiction ... that needs to be eliminated"; "resolving conflicts to avoid 'trade-offs' is the most
prominent aspect of TRIZ" [quoted, Alfano]. The separation principles ask where the competing demands "may not be
needed at the same time, in the same space, on the same scale, in the same direction" [quoted, Alfano].

---

## 2. The kinds of flaw, and the test that tells one from another

**2.1 The kinds, on one ladder** [mine, built from 1.5, the four defects of a design effort in bank A24, and the
audit's three kinds]. From the lowest level to the highest:

| kind | what it is | where it sits in 1.5 | the smallest change that removes it |
|---|---|---|---|
| fault of the test | the measurement misreports the thing | outside the system | measure again, fairly |
| fault of the build | "the thing built is not the plan" [bank A24] | outside the design | build what the design says |
| setting | a number is wrong | parameters, buffer sizes | compute the number from a measurement |
| rule | a policy says the wrong thing to do with the parts as they are | rules | replace the rule; the parts and their links stay |
| structural | the parts are right and wrongly connected: a flow, a delay, a missing or late feedback, who is told what | stock-and-flow structure, delays, loops, information flows | rewire: move, add or remove a flow or a loop between the same parts |
| architectural | a function is given to a part that cannot carry it, or one choice of part decides several functions at once | the mapping of functions to parts; the power to change structure | change what a part is, or which part carries the function |
| aim | the goal, the baseline it is judged against, or a belief about the world that the architecture was derived from, is wrong | goals, paradigm | restate the requirement solution-neutral, with a goal measured outside the system |

**2.2 Test 1, by the smallest change.** For an issue, ask what is the least that must change for it not to arise
(not: for its effect to be smaller). The row of 2.1 in which that change lies is its kind. Two riders. (a) The
change must remove the cause's term, not shrink the symptom's (2.6). (b) An issue can have a fault of the build on
top of a flaw of the design; the two are costed apart, as the audit of the kit did.
- Counterexample: the order of the ladder is not a law. "Parameters become leverage points when they go into ranges
  that kick off one of the items higher on this list" [quoted, MEA]; a number that moves a system across a
  threshold is more than a setting. The list "is tentative and its order is slithery" [quoted, MEA].

**2.3 Test 2, the best case** [mine, on ATAM 7.3 and bank P7, P21, P24]. Give the design every fault of the build
repaired and every setting and rule at its best plausible value, and compute the quality response it then has (its
floor or limit). If the scenario is still not met, the flaw is not below the architecture, and no work below that
level can meet it: "the design that violates the Independence Axiom cannot be improved. Optimization of bad designs
lead to optimized bad designs" [quoted, SUH 1.9]. ATAM asks for the reasoning to be "predictive and repeatable",
not exact: it finds "trends".
- Cannot: prove an architecture sound. A best case that meets the scenario says only that the flaw may lie lower.
- Counterexample: the best case is computed with a model; a model fitted on one build inherits that build (bank
  P58: what limits a loop is what its model left out).

**2.4 Test 3, coupling** (SUH 1.7.4, 1.8). Write the requirements without naming a solution; list the design
parameters; mark which parameter affects which requirement. If the matrix cannot be made triangular by ordering,
the design is coupled: changing one parameter to help one requirement moves another. If there are fewer parameters
than requirements it is coupled whatever is done. "Designers do not recognize a coupled design and try to make it
work by a brute force approach" [quoted, SUH 1.8].
- Counterexample: a triangular matrix is not a flaw. A decoupled design is acceptable, provided the parameters are
  set in the right order; taken for coupled and "randomly" adjusted it "appears to be dysfunctional" [SUH 1.8].
- Counterexample: independence of functions is not separation of parts. One part may serve several functions if
  they stay independent (corollary 3); and modularity has a price in the performance of the whole: "one-to-one
  mapping prevents function sharing" and decoupled interfaces add overhead [bank P71].

**2.5 Test 4, the tradeoff point and the contradiction** (ATAM 7.2; TRZ). If one property of the architecture is a
sensitivity point for two responses that move in opposite directions, every repair that only moves that property
trades one response for the other. That is a contradiction, and the discipline's answer is to remove it: find where
the two demands need not hold at the same time, in the same place, at the same scale or under the same condition,
and separate them there. A repair that picks a point between the two demands is a compromise, not a resolution.
- Counterexample: "engineering is about trade-offs" [quoted, LAM 1.1.1]; some conflicts are the problem's own and
  only a point on them can be chosen. The test tells which: a conflict made by one choice of part can be removed by
  another choice; a conflict in the requirements cannot.

**2.6 Test 5, the problem's limit or the design's.** A lower-level requirement exists only because of a higher
choice: "we cannot decompose [a requirement] without deciding first ... how we propose" to meet it; choose a horse
or an engine and "the next layer of FRs will be different" [SUH 1.7.4, 1.7.6]. So for every function that carries
a cost, ask whether the problem demands it or an earlier design choice does. A cost that only an earlier choice
demands is caused by that choice, and repairs at the function's own level leave the choice in force. The record's
hypothesis of 2 December drew the same line as "the problem's own limits" against "limits a design makes".

**2.7 Test 6, the assumption** (GAR 4; ATAM 7.1; SAL). List what each founding choice assumes about its
environment: what the parts it stands on can do, who is in control, what the baseline is. A founding choice is at
risk where an assumption is implicit, and failed where a measurement contradicts it. Size matters: "A factor of two
or three may be small enough that adjustments in the coefficients can compensate for the different orders of
growth" [quoted, SAL]; beyond that the parts no longer scale together, and adjusting coefficients does not restore
the design.
- Cannot: find an assumption nobody wrote down or measured. The authors' own first remedy is to "make architectural
  assumptions explicit" [GAR 5].

**2.8 Test 7, the marks of a workaround** [mine, each from the place named].
1. It acts on the term where the symptom shows and leaves the term of the cause in the design (KIM, fixes that
   fail: "acknowledging that the fix is merely alleviating a symptom").
2. It adds a rule, a meter or a guard whose only purpose is to keep the flaw's effect inside bounds (bank P34:
   "rules multiply where the system is not understood").
3. It adds a part that takes over what the original part was meant to do, and the more it is used the less the
   original part is asked to do (KIM, shifting the burden to the intervener: its role "increases, until it becomes
   an essential part of the system").
4. After it, the limit sits elsewhere and is of the same kind: "a faster non-limiting stage buys little and moves
   the stock" [bank P26]; when one limit is relieved, the next slowest stage becomes the limit [bank P21].
5. It closes the gap by moving the goal, or keeps a goal that is measured inside the system (KIM, drifting goals:
   "goals located outside the system will be less susceptible").
6. It needs the other workarounds to hold for its own gain to appear.
7. It brings a path that runs only in trouble (bank P49).
- Counterexample: a workaround is not always wrong. A two-pronged course, the fix now and the fundamental solution
  planned, is the text's own advice (KIM); and "sometimes you've got to get a lid on a problem before you can get
  serious about cleaning things up" [quoted, MUD]. "Whether a solution is 'symptomatic' or 'fundamental' often
  depends on one's perspective" [quoted, KIM]: the test is run from more than one viewpoint.

---

## 3. How a cause is established

**3.1 From a refutable scenario.** A quality requirement is written as stimulus, environment and "the measurable or
observable manifestation of the response"; a statement such as "the architecture shall be modifiable and robust" is
"untenable" because it is "not refutable" [quoted, ATAM 5.1, 5.3]. Without it there is no failure to explain.

**3.2 From the function, not from the symptom.** "When an existing product is analyzed for its malfunctions, most
people concentrate on symptoms rather than concentrating on functions. If a product satisfies its functional
requirements well, those symptoms ... would not have appeared" [quoted, SUH 1.8]. The worked case: engineers asked
to remove a noise studied the noise; the matrix of requirements against parameters showed which choice made it.

**3.3 Through the architecture.** The scenario is traced through the components that realise it, and at each the
attribute's own questions are asked (for time: which resources, how they are shared, what each step costs, what
waits for what). The answers that the response depends on are the sensitivity points [ATAM 4, 7.4].

**3.4 Along the decisions.** Each lower requirement is traced up to the choice that created it (2.6). The chain
stops at a requirement that is solution-neutral, or at an assumption (2.7).

**3.5 What makes a link of the chain evidence and not a story** [mine, on bank A7, A19 and P55].
1. A counterfactual in a model: with the cause's term removed, the symptom's term falls by about what was seen.
2. One cause, several symptoms: a cause that explains more than one independent observation outranks one cause for
   each.
3. The design's own record: the decision that the symptom follows from names the cause among what it depends on.
4. The rival explanations costed: faults of the build and of the test are each given their largest plausible share,
   and the gap is shown to remain.
5. Its mark: measured, computed, fitted, assumed. A cause resting on an assumed link is a hypothesis about a cause.
- "Blame the structure before the part": different people in the same structure behave alike, and causes are looked
  for near the symptom in time and place, where in a system with loops they are not [bank P55].

---

## 4. How each kind is repaired

**4.1 Each at its own level.** Fault of the test: measure again. Fault of the build: conform it. Setting: compute
it. Rule: replace it. Structural: rewire; the strongest of these is a feedback that was missing, delivered "to the
right place and in compelling form" [quoted, MEA 6], and a delay shortened. Architectural: 4.2. Aim: 4.4.

**4.2 An architectural flaw is repaired by changing the parameter that couples, not by tuning around it.**
- "Decouple or separate parts or aspects of a solution if FRs are coupled or become interdependent" (SUH,
  corollary 1). The historical case: in the first steam engine one cylinder was both heated and cooled every cycle;
  every improvement to one job hurt the other; the repair was a separate condenser, a new part for one of the two
  functions, after which each could be improved alone [SUH example 1.3].
- A contradiction is separated in time, in space, at a scale or by condition (2.5).
- The repaired design is checked again: a new solution may "create one or more different or new contradictions"
  [quoted, WIPO].
- Among designs that keep the functions independent, the one with the least to get right wins (SUH, axiom 2).

**4.3 Rebuild or repair in place** (MUD). New demands can "cut across a system's architectural assumptions in such
a ways as to make accommodating them next to impossible"; then the text says to start over. What is kept:
"discarding a system dispenses with its implementation, and leaves only its conceptual design behind"; "a thorough
post-mortem review [is] done of the old system, to see what it did well, and why it failed". The alternative is to
look "for coarse fissures along which to separate parts of the system" and rebuild behind them.
- Counterexample: "it is a judgement call, whether to rehab or [resort to] the wrecking ball"; a rebuild is
  expensive and visible, and the first version's lessons are the asset.

**4.4 A flaw of the aim.** State the requirement without naming the solution (1.4); if requirements are "defined
based on an existing design, then we will simply be specifying the FRs of that product" [quoted, SUH 1.7.3]. Put
the goal outside the system, so the system's own difficulties cannot move it (1.7). In this repository's own notes
the same rule is the baseline rule: "Always benchmark against naive forecasts. If your model cannot beat these,
something is wrong" (MECHANISMS-DATA 7.2).

**4.5 Choosing the architecture.** No kind is best everywhere and no procedure finds the best: it is chosen
function by function; modular buys change and parallel work, integral buys the performance of the whole, and "a
part can be integral inside and used as a module outside" [bank P71, P72]. All alternatives are set side by side
before any is weighed, and ranked by the evidence against each [bank A5, A7, A14].

---

## 5. What a workaround costs, in the disciplines' words

- It returns: "the reinforcing nature of unintended consequences ensures that tomorrow's problems will multiply
  faster than today's solutions" (KIM, fixes that fail).
- It hides the cause and weakens the cure (KIM, shifting the burden).
- It adds rules: "a rule is added to regulate behaviour, produces unexpected behaviour, and a new rule is added for
  that" [bank P34].
- It optimises the wrong thing (SUH 1.9).
- Counterexample to all four: where the architecture is sound and only a number or a rule is wrong, a change of
  architecture is the waste. Test 2 (2.3) is what tells the cases apart.

---

## 6. The method in one sequence (what the hypothesis follows)

1. Write the aim as refutable scenarios with the goal outside the system (3.1, 4.4).
2. List every issue seen, each with its evidence and mark.
3. Take out the faults of the test and of the build, each costed at its largest (3.5, point 4).
4. Run the best case (2.3). If the scenario fails there, go on; if not, stop at the settings and rules.
5. Write the requirements solution-neutral and the founding choices as parameters; fill the matrix (2.4).
6. For each costly function, ask whose demand it is (2.6); draw the chain to a requirement or an assumption (3.4).
7. Check the assumptions against the measurements (2.7).
8. Sort every issue by the smallest change that removes it (2.1, 2.2).
9. Sort every proposed repair by the level it acts at and by the marks of 2.8.
10. Name the tradeoff point or contradiction (2.5) and separate it (4.2).
11. Set whole architectures side by side (4.5), choose, and check the choice again with steps 4 to 7 (4.2).

---

## 7. What the bank of 2 December had, what it lacked for this question, and what is thin here

**Had.** How a line of stages behaves, fault tolerance, loops and delays, cascades; what an architecture is and
what modular and integral each buy (P64, P71, P72); the order of leverage (P22); that rules multiply where a system
is not understood (P34); structure before part (P55); a method for choosing among alternatives (A1 to A26).

**Lacked.** (1) A way to diagnose a design that has been built and has failed: its method (M0 to M9) chooses an
architecture from fields; it has no step that sorts observed flaws by level. (2) The best-case test. (3) The
coupling test and the idea of a contradiction to be removed. (4) The assumption test; its A8 lists the assumptions
of a conclusion, not those of a component about its environment. (5) The marks of a workaround; P34 names the
effect and gives no test. (6) Judging an architecture against a quality scenario with the goal outside the system.
Heuer's chapter on cause and effect stayed unread there and here.

**Thin here.** The contradiction idea rests on two short teaching texts, not on a textbook. The best-case test is
this session's formulation: the text that teaches it for performance (Smith and Williams) could not be fetched.
Classifying a defect by its repair is the idea of orthogonal defect classification, which could not be fetched;
2.2 is built without it. The handbook's detailed steps and its worked example were not read. No text read here
treats pipelines of model requests; every transfer to the kit is this session's and is marked so in the hypothesis.
