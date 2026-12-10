# ACC-O6, chemical engineering: the unread parts of four texts (reader O6, step 2 of the kit's final-design round)

In the field's own terms only; no judgment, no design. Existing account: `research-tree/build/units/kit-redo/FIELD-CHEMISTRY.md`
(K4 for X-024, K5 for X-025, K15 for X-044 and X-046). Where an entry carries a K name, it adds to that entry only what
K lacks or has differently. No laboratory procedure is written (rule 6): the reagents of X-044's examples are left out.

Plain copies and their numbering:
- X-024, X-025: `research-runs\kit-redo-2026-12-07\chemistry\<key>\text.squeezed.txt` (the copy K4 and K5 cite; the line
  numbers of STEP2-PARTLY-READ.jsonl fit this copy, not `text.txt`). Both are in a legacy encoding; minus signs of
  exponents and some symbols are lost in the text layer (for example "1027" stands for 10^-7). Where a reading of a lost
  symbol is given here it is marked "(read as)".
- X-044, X-046: `research-runs\kit-arch-2026-12-01\F\woolf-control\11-01.txt`, `11-03.txt`, lines as they are.

| id | key | lines in plain copy | lines read here | entries |
|---|---|---|---|---|
| X-046 | 11-03.txt | 207 (208 with the last line unterminated) | 38-208 (41-201 body, 202-208 references and contributors) | O6-1 to O6-10 |
| X-044 | 11-01.txt | 120 (121) | 38-121 (38-110 body, 111-121 references and contributors) | O6-11 to O6-16 |
| X-024 | c5-wsc2016-dow-debottlenecking | 370 (squeezed) | 225-316 (231-315 body; references 316-371 not read: class R) | O6-17 to O6-21 |
| X-025 | icheme-xviii-23-pfd | 646 (squeezed) | 165-626 (171-625 body; acknowledgements and references 626-647 not read: class R) | O6-22 to O6-31 |

X-044: the row marked the unread part `?`. Its headings (11-01 lines 40 to 97: Negative Feedback, Positive Feedback,
Applications, CSTR with Feedback Control, Advantages and Disadvantages, Closed Loop versus Open Loop, four examples) lie
inside what the text was fetched for (C14: the remainders of the three control texts past their first 8,500 characters;
each loop of a cascade is a feedback loop, and example 3 is a cascade), so it was read whole.

---

## O6-1. Why a single loop fails and why the inner loop is the faster variable (X-046, 11-03; adds to K15 item 4)
- What it is: a single temperature loop opens the steam valve "to the same degree expecting to get a certain flow rate
  of steam"; if the supply changes ("pipeline leakage, clogging, drop in boiler power"), "the controller will not be
  aware of it" and cannot hold the temperature. The cascade puts a flow loop inside: the outer temperature controller
  (TC1) compares with its set point and sets FC1set; the inner flow controller (FC1) compares the measured flow with
  FC1set and moves the valve. The flow loop is chosen as the inner loop "because it is prone to higher frequency
  variation": the flow measured by FC1 changes faster than the temperature measured by TC1, "since it will take a
  finite amount of time for heat transfer to occur". "the user sets the set point for loop 1 while the primary
  controller sets the set point for loop 2."
- Law: "Generally, the primary loop is a function of the secondary loop" (line 48; the relation itself did not come
  through). Quiz answer: "The output of the primary controller is the set point for the secondary controller. The
  output of the secondary controller adjusts the control variable" (line 195).
- Sizes: none stated.
- Conditions: the valve position "does not directly affect the temperature" (an upset gives a lower flow at the same
  setting), line 44. Cascade useful when: an error reaches the primary variable "only after a long period of time as it
  propagates through dead time and lag time"; long dead and lag times; "Multiple measurements with only one control
  variable are required"; "Variance occurs in multiple streams" (lines 53 to 57).
- Cannot do: none stated here (see O6-10).
- Depends on: O6-3 (the hierarchy of speeds).
- Place: 11-03 lines 41 to 57.

## O6-2. Several secondary loops under one primary; the order of tuning them (X-046, 11-03; adds to K15 item 4)
- What it is: one primary loop and one main controlled variable can drive several secondary loops. These are either
  independent of each other, or dependent, "in which case each secondary loop affects the set point of the other
  secondary loop". Example: a furnace whose master temperature controller sets the flow set points of fuels A and B,
  each with its own valve loop.
- Law: "the inner most loop should be tuned first. The loop that manipulates the set point of the inner-most loop
  should be tuned next and so for[th]" (line 52).
- Sizes: none stated.
- Conditions: "with multiple inner loops, tuning the PID becomes even more challenging, making this type of cascade
  less common" (line 52).
- Cannot do: none stated.
- Depends on: O6-1, O6-6.
- Place: 11-03 line 52; a three-level example in O6-9.

## O6-3. The hierarchy of information: conditions for a cascade (X-046, 11-03; K15 item 4 has the list, this adds the reason)
- What it is: "a hierarchy of information must be maintained. In a double loop cascade system, the action of the
  secondary loop on the process should be faster than that of the primary loop. This ensures that the changes made by
  the primary output will be reflected quickly in the process and observed when the primary control variable is next
  measured." "the master controller responds to SLOW changes in the system, while the slave controller responds to the
  high frequency, or FAST changes". "If set up in reverse order, there will be a large propagation of error." The inner
  scheme must be "tuned TIGHTLY so error is not allowed to build". "Commonly, the inner loops controls a flow
  controller, which will reduce the effect of changes such as fluctuations in steam pressure."
- Law: the five conditions (lines 75 to 79), among them "Response period of the primary loop has to be at least 4
  times larger than the response period of the secondary loop" and "The major disturbance to the system should act in
  the primary loop."
- Sizes: factor 4 between response periods (line 77). The quiz restates it the other way: "Disturbances in the
  secondary loops propagate at least four times faster than disturbances in the primary loop" (line 174, offered as
  an option of a question whose stated answer is a different option, line 191).
- Conditions: as the law.
- Cannot do: none stated.
- Depends on: O6-1.
- Place: 11-03 lines 73 to 80.

## O6-4. The cascade's equations, inner loop solved first (X-046, 11-03)
- What it is: a formal derivation for changes in the loads U1 and U2 with no change in the set point R1(t), in three
  steps: write the equations of each stage of both loops; simplify the slave loop and solve for Y2(t); simplify the
  master loop and solve for Y1(t). It holds for any process order and any of P, PI, PD, PID.
- Law: the step equations themselves did not come through (lines 61 to 71 hold only their labels). Process operators
  Gp1, Gp2 "usually of the form" (lost) "Where n is a natural number"; control operators Gc1, Gc2 depend on the
  controller; measurement operators Gm1, Gm2 "usually are just equal to 1". "here the G's are written as operators
  rather than Laplace transforms, and as such they shouldn't be divided" (line 72). Example 5 gives the loop equations
  that survived (lines 159 to 166):
  "epsilon1 = Z1 + GM2Y2"; "Z2 = Z1GC2 - Y2GC2GM2"; "X2 = U2 + Z2 = U2 + Z1GC2 - Y2GC2GM2";
  "Y2 = GP2X2 = U2GP2 + Z1GP1GC2 - Y2GC2GM2GP2" (as printed; GP1 in the third term is as the text has it);
  outer: "Z1 = R1GC1 - Y1GM1GC1"; "Y1 = U1GP1 + Y2GP1". The combined and solved forms (lines 167 to 169) did not
  come through.
- Sizes: none stated.
- Conditions: no change in set point R1 (line 60).
- Cannot do: the figures and the solved equations are not in the text layer.
- Depends on: O6-1.
- Place: 11-03 lines 59 to 72, 155 to 169.

## O6-5. Open or closed as a property of the whole cascade; cascade carrying feed-forward and feedback (X-046, 11-03)
- What it is: (a) "For a cascade control to be open loop, all control loops in the system should be open loop in
  nature ... if any of the control loops in the system is feedback-based, the system overall is considered as closed
  loop", "no matter how little the 'fedback' variable influences the system" (line 83). (b) A cascade can combine both:
  "feed-forward loops have the potential to adjust the controlled variables to the ideal states, the feedback loops in
  a mixed system check deviations to make sure the system is on track" (line 85). Example: the feed stream is the "wild
  stream" of a ratio controller that predicts the required steam flow (feed-forward, the secondary loop); a temperature
  controller on the product manipulates the ratio setting (feedback, the primary loop) (line 87).
- Law: as quoted.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O6-1; O6-15 (a second case of feed-forward plus feedback under a cascade).
- Place: 11-03 lines 81 to 87.

## O6-6. Starting up and tuning a cascade: what a loose inner loop does to the outer (X-046, 11-03; adds to K15 item 5)
- What it is: the order is in K15 (primary to manual, tune the secondary alone, return it to remote set point and put
  the primary in automatic, tune the primary; if it oscillates, reduce the primary gain). Added here: the secondary
  can be tuned by Ziegler-Nichols, then its parameters "fine tuned by introducing disturbances to the system and
  changing the parameters accordingly". If the secondary is not tight, the primary responds to the secondary's
  oscillations as well as to disturbances: "This will cause the parameters for the primary controller to be inaccurate,
  which will cause a high controller effort. This is undesirable because it will wear down the controller." The
  primary "often utilizes internal model control (IMC)", or trial and error: integral and derivative gains set small,
  a small proportional gain introduced, "The proportional gain should be tuned first then the integral and derivative
  gains can be added."
- Law: quiz answer, "The controller gain (Kc) should be reduced to reduce system oscillations" (line 193).
- Sizes: none stated.
- Conditions: "both controllers start in automatic mode" (line 91). The worked start-up (lines 98 to 101) differs from
  the steps at line 94: there, in the second stage, "the temperature controller is set to automatic mode and the flow
  controller is set to manual mode", and the temperature controller is tuned "by adjusting the output to the valve".
  Both are as the text has them.
- Cannot do: none stated.
- Depends on: O6-3.
- Place: 11-03 lines 90 to 101, 182, 193.

## O6-7. Building a cascade algorithm in seven steps, with an incidence graph to check the signs (X-046, 11-03)
- What it is: (1) the goal, the ultimate output to change, and the "tool": the physical property that most directly
  accomplishes the change (here the steam flow rate); (2) how the tool physically affects the output; (3) how the
  output must act back on the tool (resist change: an increase in TC1 must decrease FC1, "negative feedback"); (4)
  which valve or sensor most directly affects the tool (V1, "the 'closest' controllable component"); (5) all valves
  and sensors between the output and that valve (here only FC1); (6) an incidence graph, using set points of the
  sensors "because you cannot control what these sensors read (you can only control their set points)", and confirm
  that the tool-output relation is consistent with it; (7) build the algorithm from the graph, following the sign of
  each change around the loop.
- Law: the chain of signs (line 117): TC1 up (+) gives FC1set down (-) gives V1 down (-) gives flow down (-) gives
  TC1 down (-), "completing the negative-feedback mechanism initially desired". Equations (1) and (2) are lost.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O6-1.
- Place: 11-03 lines 102 to 119.

## O6-8. Failure of the master (X-046, 11-03; held in K15 item 6, nothing differs)
- K15 item 6 holds lines 120 to 123 whole. The quiz adds the cost: "Increased amounts of equipment and instrumentation
  may drive up the cost of the process" (line 192, already in K15 item 8). No new entry.

## O6-9. Three-level cascade around a slow measurement (X-046, 11-03, example 1)
- What it is: a product purity held by a composition controller, which is "typically slow to react since it takes time
  to analyze the samples". To correct for its lag, a temperature controller at the top of the column gives "a rough
  idea of the product composition", and a flow controller sits on the reflux stream. Chain: composition controller
  sends its signal to the temperature controller's set point; the temperature controller outputs the set point of the
  flow controller; the flow controller moves the valve. "This cascade control allows the system to react to
  disturbances quickly." Alternatives named: composition with flow only, or composition with temperature only.
- Law: none stated.
- Sizes: purity target: mass fraction of component C greater than 0.8 (line 125). (Column temperatures of the example
  are process conditions and are left out.)
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O6-2, O6-3.
- Place: 11-03 lines 124 to 130.

## O6-10. Saturation of the inner actuator: the cause and the added loop (X-046, 11-03, example 2; adds to K15 item 7)
- What it is: TC cascaded to FC1, which moves V2; V2 fully open and the temperature still low. "the controller
  surpasses the saturation limit of the actuator (V2)". Cause named: "a disturbance in the steam supply from the boiler
  because of increased steam demand from other processes" (the boiler "also supplies steam to other equipment"). The
  repair: "In addition to controlling V2, FC1 also controls FC2, which in turn will control V4" (the boiler's fuel).
  Side effect without it: "the I- part of a PID controller would also windup, preventing the system from responding."
- Law: none stated.
- Sizes: conversion above 99.95% required (line 133); a further example (lines 144 to 148) is K15 item 8.
- Conditions: shared supply; water supply assumed unlimited (line 137).
- Cannot do: none stated.
- Depends on: O6-1.
- Place: 11-03 lines 131 to 142.

## O6-11. Negative and positive feedback (X-044, 11-01; adds to K15 item 1)
- What it is: negative feedback: "a change (increase/decrease) in some variable results in an opposite change
  (decrease/increase) in a second variable"; it "leads to a tight control situation whereby the corrective action taken
  by the controller forces the controlled variable toward the set point, thus leading the system to oscillate around
  equilibrium". Positive feedback: a change in one variable gives "a subsequently similar change" in a second; the
  system may diverge, run away "toward infinity, risking an expansion or even an explosion, or run away toward zero,
  which leads to a total blocking of activities" (figure caption: "Exponential Growth and divergent behavior, no
  intermediate situation"). Illustrations: a population and its death rate (negative), the same population and its
  birth rate (positive).
- Law: as quoted. "Unless stated explicitly, the term feedback control most often refers to negative feedback" (line 39).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: 11-01 lines 38 to 49.

## O6-12. Mixed negative and positive feedback on one vessel's feeds (X-044, 11-01)
- What it is: three arrangements on a stirred tank whose state a computer reads through two electrodes and corrects by
  pump rates: (a) one pump for all feeds, its rate set by negative feedback; (b) one feed on its own pump under negative
  feedback, the others at constant rate; (c) two pumps, one under negative feedback and one under positive feedback (on
  a deficiency it lowers the other feeds' rate). "by combining feedback controls, such as in [arrangement c], output
  concentrations and operating conditions can be maintained at the desired state much more effectively than by only
  using one type of feedback control." (Reagents left out, rule 6.)
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O6-11.
- Place: 11-01 lines 50 to 58 (source cited: Dolnik and others 1997).

## O6-13. Feedback's parts and its further limits (X-044, 11-01; adds to K15 item 1)
- What it is: what K15 lacks: "A feedback control system consists of five basic components: (1) input, (2) process
  being controlled, (3) output, (4) sensing elements, and (5) controller and actuating devices"; it tracks "the
  system's overall performance" (line 61). Limits added: "This results in the possibility of substantial deviation
  throughout the entire process. The system could possibly miss process output disturbance and the error could
  continue without adjustment. Generally, feedback controllers only take input from one sensor. This may be
  inefficient if there is a more direct way to control a system using multiple sensors. Operator intervention is
  generally required when a feedback controller proves unable to maintain stable closed-loop control" (line 62).
- Law: closed loop: "the controller C takes the difference e between the reference r and the output to change the
  inputs u to the system" (line 66). "Feedback Controller = Closed Loop Controller; Non-Feedback Controller = Open Loop
  Controller" (lines 72 to 73).
- Sizes: example tolerance, water held at 65 degC +/- 1 degC (line 75).
- Conditions: "It is important to look at the exact application the control will be used for before determining which
  type of control will be the best choice" (line 60). "feedback, or closed loop, controllers are generally recognized
  as the more reliable control system" (line 70).
- Cannot do: as quoted at line 62.
- Depends on: O6-11.
- Place: 11-01 lines 59 to 73.

## O6-14. Choosing feedback or feed-forward from the inputs that vary and how tight the control must be (X-044, 11-01, example 2)
- What it is: two cases decided. (1) A stream that must not fall below a limit and where the corrective agent should be
  used sparingly, with "important fluctuations [in] two process inputs": feed-forward or feed-forward with feedback,
  because "very tight process controls are desired" and "A feed-forward system can adjust to changes in inputs before
  they cause deviations". (2) "only one monitored variable ... and only one manipulated variable", minor fluctuations
  "not critical": feedback, since feed-forward "would be hard to implement ... since the [feed] may fluctuate and is not
  monitored".
- Law: none stated beyond the two rulings.
- Sizes: limit pH 6 in case 1 (line 89).
- Conditions: a feed-forward needs the disturbance measured (line 90).
- Cannot do: none stated.
- Depends on: O6-13.
- Place: 11-01 lines 86 to 90.

## O6-15. A feedback loop and a feed-forward loop both feeding one inner flow loop (X-044, 11-01, example 3)
- What it is: a feedback controller on the outlet temperature, found insufficient because a second input (the steam's
  temperature, varying by season) also moves the outlet. Repair: cascade. The old feedback controller now reports to
  the flow controller before the steam valve; a temperature controller on the steam before the valve, a feed-forward
  controller, also drives that flow controller. "Thus the primary control loops, the feed forward and feedback control
  loops, comprise the secondary control loop in the cascade control." It is cited as an example "of combining several
  control architectures ... and why a feedback controller in not necessarily the most accurate control".
- Law: none stated.
- Sizes: none stated.
- Conditions: two independent sources of variance, one measured before it acts (lines 93, 96).
- Cannot do: none stated.
- Depends on: O6-1, O6-5.
- Place: 11-01 lines 91 to 96.

## O6-16. One level, two manipulated flows, each by feedback or by feed-forward through the mass balance (X-044, 11-01, example 4)
- What it is: a tank fed by an uncontrolled flow f1 and a manipulated flow f2, drained by a manipulated f3; level h
  measured; compositions cannot be measured. Configuration (i), manipulate f2 with f3 constant: feedback, h up gives f2
  down; feed-forward, f1 up gives f2 down, "You are indirectly controlling h due to the mass balance." Configuration
  (ii), manipulate f3 with f2 constant: feedback, h up gives f3 up; feed-forward on f1 (the text's line 109 reads
  "when it goes up, you can reduce f3, and when it goes down, you can reduce f3", as printed).
- Law: the mass balance (not written out).
- Sizes: none stated.
- Conditions: all three flows measurable, compositions not (line 98).
- Cannot do: none stated.
- Depends on: O6-13.
- Place: 11-01 lines 97 to 110.

---

## O6-17. Improvements that are guaranteed and improvements that are theoretical (X-024; adds to K4 item 3)
- What it is: K4 has the four types. Added: type 2 planning and scheduling is found with "mathematical programming
  models" (number and size of batches, allocation to trains, sequence); "In our case study, transitions and cleaning add
  significant processing time, and the focus is on minimizing these. These recommendations may be brought back to the
  simulation environment for rigorous analysis." Operating discipline means "reducing the variability around manual
  tasks by implementing training programs or updating work processes". Before debottlenecking, improvements are split:
  those that "can guarantee a certain improvement in processing time (e.g. Type 1, Type 2 (equipment upgrades), Type
  4)" and those that "can improve a certain processing time in theory (e.g. Type 2 (operating discipline, planning and
  scheduling), Type 3)". Operating discipline "is inherently hard to guarantee, as they involve imperfect human
  involvement"; scheduling gains are hard to guarantee because of "a certain supply chain or inventory policy" or "changing
  product mix that will change batch-train allocation".
- Law: "we stack guaranteed improvements while respecting this technical constraint, and then implement theoretical
  improvements on top of these. Different theoretical improvement scenarios can be analyzed by appropriately rolling
  back the guaranteed improvements" (lines 246 to 248). The technical constraint: "the maximum speed-up that is
  technically possible with the improvements that can guarantee processing time reduction" must be specified first
  (lines 244 to 245).
- Sizes: none stated here (see O6-20).
- Conditions: as quoted.
- Cannot do: none stated.
- Depends on: K4.
- Place: squeezed lines 226 to 248.

## O6-18. The debottlenecking decision sequence: add improvements until the target is passed, then back off (X-024)
- What it is: first see whether the improvements are enough for the target; if so, "specify which improvements will
  achieve the target exactly", so that "(1) the investments or improvements we propose are most effective and not
  wasteful; and (2) we do not invest excessively by overshooting our target". It "includes iterated measure, analyze,
  and improve steps of the Six Sigma DMAIC process".
- Law: the eight steps (lines 257 to 276), quoted in short: 1 "Analyze operations - Run simulation to obtain step times
  by product and by train"; 2 "Identify improvement opportunities - Determine the average gap between largest and
  smallest step times on high volume products on each train. If guaranteed improvement (Phase I) opportunities have been
  exhausted, consider theoretical improvements (Phase II)"; 3 "narrow down on a specific cycle time improvement or change
  in operations on each train, and choose the most economical investment option that delivers this improvement. If
  budget is already exhausted, eliminate improvement options that involve capital"; 4 "Code in improvements in the
  simulation, and if all improvement opportunities are not exhausted return to Step 1"; 5 "If production targets are
  not achieved, deem it infeasible and exit, reporting the best possible improvement, cost, and shortfall"; 6
  "Backtrack - Roll back most recent set of cycle time improvements in simulation"; 7 "Simulate; if production targets
  are still achieved, return to Step 6, else proceed"; 8 "Use a binary search to converge to precise cycle time
  improvement recommendations for each train. Ensure that the 30-day target is met with high probability."
  Why it works: "when we backtrack, we have a roadmap as to which improvements to be more conservative about at each
  backtracking step. Once we have done Phase I, different Phase II scenarios can be tested on top of these" and once
  plant staff pick the most realistic Phase II scenario, Phase I is rolled back "to determine the precise set of
  cost-effective cycle time improvements that we need to invest in" (lines 284 to 289).
- Sizes: 30-day production target (line 275).
- Conditions: guaranteed (Phase I) before theoretical (Phase II) (line 261); budget limit (line 265).
- Cannot do: if the target is not met after all opportunities, the method reports infeasibility with the shortfall
  (lines 269 to 270).
- Depends on: O6-17, O6-19.
- Place: squeezed lines 249 to 276, 284 to 289.

## O6-19. How many simulation replications per scenario (X-024)
- What it is: each scenario's number of replications is computed by a sequential rule cited from Law and Kelton 2000,
  from a desired absolute error, a confidence level and the standard deviation obtained from an initial set of
  replications.
- Law: the symbols are lost in the text layer; what survives reads "() = min { 0 | -1,1-/2 }, 2(0)" with "where [beta]
  is the absolute error desired, and [alpha] is the confidence level. [S](0) is the standard deviation obtained using
  0initial replications" (lines 277 to 283; the bracketed letters are lost and are named here only by their roles). The
  surviving fragments show a minimum over a count not below the initial count, a quantile with subscript "-1,1-/2", and
  a variance from the initial replications.
- Sizes: none surviving.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: squeezed lines 277 to 283.

## O6-20. The case's iterations and the per-unit cap (X-024; adds to K4 item 6)
- What it is: the waterfall of step times over nine iterations. "Iterations 1--5 represent guaranteed improvements";
  iteration 6 operating discipline; 7 balancing of batches on trains; 8 rescheduling to minimise transitions and rinses
  between campaigns; 9 "the final backtracking step which we implement when we see that the implemented improvements
  overshoot the target". When the bottleneck unit has reached its cap the next unit is improved: "In Iteration 3, Unit
  III is still the main bottleneck in Train 1. However, the 45 min improvement limit has been hit in Iteration 2, so
  Unit II is improved instead. This still delivers a 1 day overall time improvement."
- Law: none beyond the sequence.
- Sizes: cap: "not feasible to improve cycle times in Units II and III beyond 45 minutes" (line 298); 1 day overall gain
  from iteration 3 (line 301); "Total production times for all trains after Phases I and II (Avg. = 29.9 days)" (figure
  5 caption, line 303), against the 30-day target. Figure 6 (lines 306 to 307) shows cycle-time gains per iteration
  and "extent of roll back"; its values did not come through.
- Conditions: as stated.
- Cannot do: none stated.
- Depends on: O6-18.
- Place: squeezed lines 290 to 307.

## O6-21. What the method claims (X-024, conclusions)
- What it is: "Given an target throughput and a set of improvement options, the decision sequence sifts through a set of
  improvement options efficiently. It considers costs, process time variability, and feasibility of improvements";
  the classification, "the use of mathematical optimization as a sub-step, and the backtracking method facilitate the
  recommendation of specific improvements while avoiding wasteful expenditure".
- Law: none. Sizes: none stated.
- Conditions: "a multi-product sequential-parallel batch process plant"; the method is called "very generally
  applicable" (line 309) on the evidence of one case.
- Cannot do: none stated.
- Depends on: O6-17, O6-18.
- Place: squeezed lines 308 to 315.

---

## O6-22. Integrity levels for continuous use, in failures per hour (X-025; adds to K5 item 3)
- What it is: K5 has the years. The table (IEC 61511-1 table 4) gives the range of the dangerous failure rate per hour;
  the MTTF column "is not part of the standards", the authors add it because in the process sector "time tends to be
  measured in years rather than hours".
- Law: (read as) SIL 4: 10^-9 <= lambda < 10^-8 per hour; SIL 3: 10^-8 to 10^-7; SIL 2: 10^-7 to 10^-6; SIL 1: 10^-6
  to 10^-5 (printed "1029 l , 1028" and so on, minus signs lost).
- Sizes: as the law; MTTF as K5.
- Conditions: continuous or high-demand mode.
- Cannot do: none stated.
- Depends on: K5.
- Place: squeezed lines 164 to 174.

## O6-23. The methods the standard offers for setting levels, and what each needs before use (X-025)
- What it is: five methods: semi-quantitative (with fault and event trees); safety layer matrix (semi-qualitative);
  calibrated risk graph (semi-qualitative in the standard, semi-quantitative to some practitioners); risk graph
  (qualitative); layer of protection analysis, "weighted toward the quantitative end". They "do not provide an
  exhaustive list"; "All of these methods require some degree of tailoring to meet the requirements of an individual
  company, together with training of the personnel who will apply them, before they can be used successfully."
- Law: none. Sizes: none stated.
- Conditions: LOPA "is less well known in the UK" (line 191).
- Cannot do: as quoted.
- Depends on: none.
- Place: squeezed lines 175 to 192.

## O6-24. How the levels fall over a typical plant's functions, and what a high level signals (X-025)
- What it is: across one installation most functions need no integrity level; a level 3 or 4 requirement means the
  design leans too much on the instrumented system: "it is reasonable to investigate the use made of the basic process
  design and other protection layers in risk reduction and whether undue reliance is being placed on the SIS; and
  indicates a serious need for redesign."
- Law: none.
- Sizes: Table 3, "a reasonably typical offshore gas platform", 300 functions. The extracted columns are shifted; (read
  as, the only reading under which counts and percentages agree) SIL 4: 0 (0%); SIL 3: 0 (0%); SIL 2: 1 (0.3%); SIL 1:
  18 (6.0%); none: 281 (93.7%); total 300 (100%). "Typically in the process sector there might be a single SIL3
  requirement in an application of this size, while identification of SIL4 requirements is very rare" (lines 196 to 198).
- Conditions: "wide variation from installation to installation" (line 194).
- Cannot do: none stated.
- Depends on: none.
- Place: squeezed lines 193 to 214.

## O6-25. Protection that acts after the event (X-025)
- What it is: functions invoked after a loss of containment, a fire or an explosion (fire and gas detection, emergency
  shutdown). Two problems: consequences already present cannot be prevented, so "The initial consequences must be
  separated from the later consequences"; and the event "may develop and escalate to a number of different eventual
  outcomes ... depending on a number of intermediate events", whose likelihoods are "a specialist task, often based on
  event trees".
- Law: none. Sizes: demand rates of such functions "very low, e.g. 1 in 1,000 to 10,000 years" (line 256).
- Conditions: see O6-27 (risk graphs fail here; QRA and quantitative LOPA do not).
- Cannot do: none stated.
- Depends on: O6-26.
- Place: squeezed lines 215 to 226, 254 to 268.

## O6-26. Quantitative risk assessment: when its number holds (X-025)
- What it is: fault trees, event trees or reliability block diagrams (fault and event tree together: a cause-consequence
  diagram); the top event is a hazard; its frequency and the risk can be calculated "provided that: appropriate failure
  models are chosen for each basic event or block; accurate data is available for the particular environment for each
  of the failure modes, repairs and tests; and all the relationships are correctly modelled".
- Law: "However well a QRA has been done it does not provide an absolute indication of the residual risk. A sensitivity
  analysis of the data and assumptions is a fundamental element of any QRA" (lines 243 to 245).
- Sizes: none stated.
- Conditions: data: "many business sector reliability databases have not been maintained. Therefore numerical estimates
  of risk will take the form of a range and judgement will be required" (lines 532 to 535); "The problems with the data
  also apply if LOPA is used for quantitative assessments" (line 536). The regulator's guidance cited: numerical
  estimates "by themselves can ... be misleading" and "should be combined with other information from engineering and
  operational analyses" (lines 525 to 529).
- Cannot do: Table 8: "The precision may be an illusion, particularly in the assessment of human factors"; must be
  reviewed by those who understand the diagrams; "very time-consuming" (lines 575 to 581). Advantages there: complex
  systems, many failure models, done by one person, shows dependencies, a number, tools, after-the-event functions.
- Depends on: none.
- Place: squeezed lines 227 to 245, 523 to 536, 556 to 589.

## O6-27. Risk graphs as a screen: their imprecision and when it averages out (X-025)
- What it is: a fast means "of quickly assessing and screening a large number of safety functions so as to allow effort
  to be focused on the small percentage of critical functions"; needs calibration to the company's risk criteria.
- Law: "It is inevitable that a method with 5 parameters -- C, F, P, W and SIL -- each with a range of an order of
  magnitude, will produce a result with a range of 5 orders of magnitude" (lines 539 to 541).
- Sizes: 5 parameters, each one order of magnitude wide, result 5 orders wide; after-the-event demand rates of 1 in
  1,000 to 10,000 years are "off the scale of most of the risk graphs used" (lines 256 to 257).
- Conditions: calibrate "on a conservative basis to avoid the danger that they under-estimate"; appropriate "when a
  number of functions protect against different hazards, which are themselves only a small proportion of the overall
  total hazards, so that it is very likely that under-estimates and over-estimates of residual risk will average out
  when they are aggregated. Only in these circumstances" is it "suitable and sufficient" (lines 542 to 549). Functions
  found at SIL 2 and above carry large capital and running costs (redundancy, maintenance, more frequent proof tests,
  data gathering) and "should therefore be re-assessed using a more refined method" (lines 550 to 554).
- Cannot do: after-the-event outcomes, whose consequences range "from a single injured person to major loss of life"
  and are "potentially random"; "such a coarse tool ... can hardly be considered suitable and sufficient" (lines 261 to
  265). Table 8: only appropriate where residual risk is very low against the total; must be adjusted for alarms and
  mechanical devices (lines 575 to 589).
- Depends on: none.
- Place: squeezed lines 246 to 268, 537 to 554, 556 to 589.

## O6-28. Layer of protection analysis: the layers, the credit each may take, the ratio that sets the level (X-025; adds to K5 items 1 and 2)
- What it is: start from all hazards found by HAZOP or other identification; for each: consequence ("Impact Event
  Description"), severity level, every initiating cause, the frequency of each. Layers credited: general process design;
  the basic process control system ("Failure of a process control loop is likely to be one of the main Initiating
  Causes. However, there may be another independent control loop that could prevent the Impact Event"); alarms;
  additional mitigation and restricted access (lowers the severity; equivalent to the F and P parameters of the risk
  graph); independent protection layers. From the initiating frequency and the probabilities of failure on demand of all
  layers, an intermediate event likelihood is computed per initiating cause; "The process must be completed for all
  Initiating Events, to determine a total Intermediate Event Likelihood" and compared with the target mitigated event
  likelihood; "So far no credit has been taken for any SIF".
- Law: "(Intermediate Event Likelihood)/(Mitigated Event Likelihood) gives the required RRF (or 1/PFD) of the SIF";
  the inverse ratio gives the required PFD (lines 332 to 337).
- Sizes: alarms: credit "up to a RRF of 10", provided the alarm "is independent of the BPCS, sufficient time for an
  operator to respond, and an effective action to take (a 'handle' to 'pull')" (lines 317 to 319). An independent
  protection layer must meet criteria "to be assured that it is genuinely independent of other protective layers and
  achieves RRF >= 10" (read as; printed "!10"); "Relief valves and bursting disks usually qualify for RRF >= 100" (lines
  324 to 326). Table 4, target mitigated event likelihoods by severity: minor (serious injury at worst), no specific
  requirement; serious (serious permanent injury or up to 3 fatalities), < 3E-6 per year, "1 in >330,000 years";
  extensive (4 or 5 fatalities), < 2E-6 per year, "1 in >500,000 years"; catastrophic (> 5 fatalities), "Use F-N curve"
  (lines 282 to 291; the row boundaries are as extracted). Table 5, initiation likelihood: low < 1 in 10,000 years;
  medium 1 in > 100 to 10,000 years; high 1 in 100 years (lines 310 to 314).
- Conditions: severity and likelihood may be semi-quantitative (bands) or quantitative (a specific estimate, F-N curves)
  (lines 295 to 300).
- Cannot do: see O6-30.
- Depends on: K5 (the law of independent layers).
- Place: squeezed lines 269 to 337.

## O6-29. Two worked analyses: a compressor and a pipeline (X-025)
- What it is: the layer analysis carried out, row by row.
  Compressor (overpressure downstream of a gas-turbine-driven compressor; explosion hazard only; three initiating cases:
  A a sudden rise of source pressure, B closing a valve downstream, C failure of the control system). The tolerable
  band (ALARP) of individual risk per annum was (read as) 10^-3 to 10^-6; target mitigated likelihood (read as) 10^-7.
  Text: "The worst case Intermediate event likelihood was [10^-2] and thus a ... (SIF) Probability of Failure on Demand
  (PFD) of [10^-5] is required" (lines 364 to 366). Table 6 rows (columns as the multiplication confirms): A, initiation
  0.01 ("no event in over 30 years and no upstream compression"), process design 0.1 (source of ignition required;
  classified area), control system 0.1, alarms no credit ("Not time for operator to respond"), restricted access "20
  mins per day implies 1/72", intermediate 1.4E-6, SIF PFD "0.7" as printed, mitigated 1E-7. B, initiation 1 to 0.1
  ("includes many valves"), same layers, intermediate 1.4E-4 to 1.4E-5, SIF PFD 7E-4 to 7E-3, mitigated 1E-7. C,
  initiation 0.1, control system "No protection as BPCS failed", intermediate 1.4E-4, SIF PFD 7E-4, mitigated 1E-7.
  (The text's 10^-2 and 10^-5 do not match the table's figures; both are as printed.)
  Pipeline (liquid that evaporates on release; passive fire protection), Table 7: (1) escalated jet fire, up to 50
  fatalities including the public; initiation 2.33E-03 per year (1 in 430 years); ignition PFD 1 in 10; operator manual
  isolation by a motor-operated valve, failure 1 in 10, "No credit taken in 'Intermediate event likelihood'";
  directional probability 1/6 = 0.167; intermediate 1 in 26E03 years; "RRF required from SIF to isolate the pipeline
  (automatically or manually) = 385, Pfd is 1/385 = 0.0026 = SIL2"; limit for a 50-fatality event 1 in 100,000 years,
  target 1 in 10 million years; "could not be achieved with one valve alone. However, having a separate manual valve
  available as a backup would make SIL2 achievable." (2) jet spray fire at a slug catcher after passive protection
  fails, more than 20 minutes after the first event without blowdown; initiation 1.9E-03 per year (1 in 520 years);
  ignition 1 in 10; operator blowdown "1 in 10, but partial functionality of blowdown SIF still required, so no credit
  taken"; exposure 20 minutes per day; intermediate "5 in 1.6 million years"; RRF 16, PFD 1/16 = 0.06 = SIL1; up to 50
  fatalities; protection endurance "specified for 20 minutes, based on achieving blowdown". (3) BLEVE after passive
  protection fails at the liquid header, more than 120 minutes after the first event; initiation 1.9E-03 (1 in 520
  years); ignition 1 in 10; no mitigation; intermediate 1 in 5,200 years; RRF 20, PFD 1/20 = 0.05 = SIL1; up to 10
  employee fatalities at the muster point; limit 1 such event in 1,000 years, target 1 in 100,000 years; endurance 120
  minutes.
- Law: as O6-28.
- Sizes: as given in the item.
- Conditions: staff not in the building more than 15 minutes at a time and 20 minutes a day; no occupied buildings
  within 100 m (lines 357 to 362).
- Cannot do: none stated.
- Depends on: O6-28.
- Place: squeezed lines 338 to 522 (tables 6 and 7 at 373 to 516, columns interleaved in the text layer).

## O6-30. Which method when: screen all, refine the high ones (X-025, discussion and conclusions)
- What it is: "there is no ideal candidate to cover all requirements". LOPA's own advantages: semi-quantitative or
  quantitative; "Used quantitatively the logic of the analysis can still be developed as a team exercise, with the
  detail developed 'off-line' by specialists"; explicit credit for alarms and relief valves, which risk graphs take as
  adjustments; "A semi-quantitative analysis of a high SIL function can be promoted to a quantitative analysis without
  changing the format"; shared understanding of the uncertainties in the team (lines 592 to 605). Table 8: LOPA as a
  filter and for precise analysis; uncertainty reduced when quantitative "so that the assessment does not need to be so
  conservative"; but slower than risk graphs and heavier on the team's time, "not so visual".
- Law: "Should the total number of functions requiring assessment be small (<10) and acceptable reliability data
  available then our experience would be to apply LOPA in a semi-quantitative manner. However on new installations the
  number of functions ... can be very large ... we would recommend the use of risk graphs initially for all required
  functions ... and then repeat the assessment using LOPA for those functions assessed as >= SIL2" (lines 610 to 618;
  "<" and ">=" read as).
- Sizes: risk graphs "approx. 25 functions assessed per day on average"; LOPA "approx. 5 functions assessed per day on
  average" (lines 616 to 618); fewer than 10 functions for LOPA alone (line 610).
- Conditions: every method needs "a corporate risk policy defining what risk level is deemed acceptable from both
  individual and societal perspectives" (lines 619 to 622). The standards cover the safety of people only (line 623).
- Cannot do: as stated per method in O6-26, O6-27.
- Depends on: O6-26, O6-27, O6-28.
- Place: squeezed lines 556 to 625.

## O6-31. A note on the read part's boundary (X-025)
- The row gives lines 1 to 170 as read; K5 cites up to 170. Lines 164 to 174 (Table 2 and its note) were read again
  here for O6-22. Nothing else before 171 was read.
