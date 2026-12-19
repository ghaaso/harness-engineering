# Chemistry and chemical engineering: the mechanisms that were lost, each with its law, its sizes and its conditions

Fetch session 1 of the kit's redo round, 7 December 2026. In the field's own terms only. Nothing here is carried
over to the kit: that is the next session's work. Places are line numbers of the `text.squeezed.txt` file (the
extracted text with blank lines and runs of spaces removed) in the source's folder under
`C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\chemistry\`. Inventory ids (C1 ...) are those
of `LOST-INVENTORY.md`. How much of each text was read is in `SOURCES-INDEX.md`. No reaction, reagent or
condition is recorded: where a text gives them, they were passed over.

Each entry: (1) what it does and its law; (2) sizes and conditions; (3) what it depends on; (4) what it cannot do;
(5) the place.

## K1. Heat integration by the pinch: the target is computed before any design exists (C8)

Source: Rokni, "Introduction to Pinch Technology", Technical University of Denmark, 2016 (`c8-dtu-pinch-tech-1`).

1. **What it does.** A process has streams that must be cooled (hot) and streams that must be heated (cold).
   Instead of designing heat exchangers and seeing what is left for the utilities, the method first computes the
   least external heating and cooling that any design could reach, and only then designs to that target.
   - Cut the temperature scale into intervals at every stream's inlet and outlet temperature. In each interval the
     surplus or deficit is the interval's width times (sum of the hot streams' heat-capacity rates minus the cold
     streams') (lines 115 to 163, equation 2 at 221 to 228).
   - Cascade the surpluses downwards from the hottest interval, starting from zero. A negative running total would
     mean heat moving from cold to hot: impossible. Add the most negative value to every entry. The amount added
     at the top is the minimum external heating; what leaves at the bottom is the minimum external cooling; **the
     place where the running total is zero is the pinch** (lines 208 to 248).
   - Three rules follow, "often called as pinch rules" (lines 273 to 280): no external cooling above the pinch; no
     external heating below it; no exchanger carrying heat across it. "Violation of any above rules results in
     higher energy requirements than the minimum requirements theoretically possible."
   - **"The pinch point divides the process into two separate systems which means that the areas below and above
     the pinch point should be designed separately"** (lines 281 to 283). Design starts at the pinch, "the most
     constrained part of the problem", and works outwards (lines 468 to 482). Matches next to the pinch must obey
     an inequality on heat-capacity rates (hot not above cold just above the pinch; the reverse just below), and
     a stream is split when the count of streams or the inequality cannot otherwise be met (lines 285 to 289, 483
     to 496). Away from the pinch the inequality no longer binds (lines 545 to 546, 579 to 580).
   - The law of the count: the minimum number of exchange units is (hot streams + cold streams + utilities - 1),
     taken above and below the pinch separately and added (lines 596 to 612, equation 5).
2. **Sizes and conditions.** Worked case, five streams: external heating falls from 14,570 kW (no recovery) to a
   computed minimum of 1,710 kW, cooling from 13,140 kW to 280 kW, at a minimum approach of 10 degrees; units: 2
   below the pinch, 5 above (lines 109 to 114, 245 to 248, 607 to 612). The approach temperature is the one free
   parameter and is a trade: an exchanger at 10 degrees "is about 90% smaller" than one at 1 degree; energy cost
   rises and capital falls as it grows, with an optimum between (lines 294 to 316). Typical values by industry: 3
   to 5 degrees (low-temperature processes), 10 to 20 (chemical, petrochemical), 20 to 40 (refining, because of
   fouling) (lines 647 to 657). Conditions: steady state, constant heat capacities.
3. **What it depends on.** One conserved quantity (heat) with one quality scale (temperature) along which it can
   only flow downwards; every stream's duty known before design; a single approach limit.
4. **What it cannot do.** "There is not any clear method in designing the" network itself: after the target, "the
   designer shall try different networks" guided by the rules (lines 475 to 477). Streams forbidden to exchange
   (safety, corrosion, pressure) need "special treatment ... out of the scope" (lines 291 to 293). The target says
   nothing about cost until the approach temperature is chosen.
5. **Two further laws of placement** (lines 716 to 803, 804 to 825). A heat engine is rightly placed wholly above
   or wholly below the pinch, never across it; a heat pump only across it. The "plus-minus principle": the hot
   utility target falls with any increase in hot-stream duty or decrease in cold-stream duty above the pinch (and
   the mirror below); shifting a hot stream from below to above the pinch, or a cold one from above to below,
   lowers the target.
6. **The order of design changes with it.** Traditional: the core process is designed with fixed flows and
   temperatures, heat recovery afterwards, utilities take the rest. With the pinch: targets for recovery and
   utilities are set "ahead of design", together with the core (lines 623 to 628, 673 to 677). The same analysis
   has been extended to water, hydrogen and whole sites (lines 826 to 859).
7. **Place.** `c8-dtu-pinch-tech-1/text.squeezed.txt`, read whole (925 lines). Figures did not come through.

## K2. Many small reactors side by side: equal flow is designed into the shape (C7)

Source: Tonomura, Noda and Hasebe, "Shape design of channels and manifolds in a multichannel microreactor using
thermal-fluid compartment models", Frontiers in Chemical Engineering 2022, CC BY (`frontiers-numbering-up`).

1. **What it does.** Throughput is raised not by enlarging one reactor but "by parallelizing microreactors and/or
   microchannels within the microreactor. This numbering-up method ensures that research results carried out in a
   single microchannel can be directly applied to the design" of the plant (lines 44 to 45, 62 to 64). A
   multichannel reactor has three sections: an inlet manifold that distributes, the parallel channels that react,
   an outlet manifold that collects (lines 125 to 128). Output rises by more channels per reactor and by stacking
   reactors (lines 130 to 132).
2. **The law.** Every channel must see the same flow: "If the flow distribution among the microchannels is not
   uniform, the product quality may deteriorate. The flow equipartition ... is required in order to get the same
   residence time, which results in the same conversion and selectivity" (lines 92 to 97). The distribution is set
   by the manifold's shape: the manifolds are "the critical space" (lines 97 to 100). It is computed from a
   network of resistances: each channel one compartment, each manifold cut into as many compartments as there are
   channels, pressure and mass balances written around each loop (lines 190 to 207, equation 2). The model holds
   "under laminar flow conditions where the relationship between pressure drop and the flow rate in each channel
   is linear, and the additional pressure drops at entrance, exit, corner, branching, and merging of channels are
   negligible" (lines 197 to 201).
3. **"Control by design"** (lines 282 to 291). In the designed reactor "flow rate of each channel is implicitly
   controlled by the shape design of the manifolds" and temperature and reaction time "by the shape design of the
   microchannels": "the mechanisms of controllers are embedded to the reactor as the channel shape". This "makes
   it possible to achieve given operating conditions without incorporating a large number of sensors and
   actuators in a small device".
4. **Sizes and conditions.** Case study: twenty channels, a trapezium manifold; the optimised manifold gives equal
   flow in all channels where the conventional one does not (lines 276 to 281). A channel whose width widens from
   inlet to outlet (narrow where the reaction is fast, wide where it is slow) holds the temperature level along
   its length; by-product yields 12 % and 16 % against 14 % and 20 % for a straight channel; productivity up 6 %
   (lines 234 to 256). A national project of 2002 to 2009 built nine micro pilot plants (lines 64 to 69). A
   simple model is used for the basic shape and the rigorous simulation only afterwards, because rigorous
   optimisation needs a simulation per design variable per step (lines 62 to 80, 122 to 129).
5. **What it depends on.** Identical channels; linear flow resistance; the thermal and the flow design separable
   (true only "if reaction progress can be neglected in the inlet and outlet manifolds", lines 142 to 146).
6. **What it cannot do.** The simple model misses "shortcut flow observed at the corners", so its predicted
   residence-time curve rises late (lines 364 to 366, 348 to 352). A blocked channel changes the distribution for
   all the others; detecting which channel is blocked from few sensors is the subject of the second paper on disk
   (`mdpi-parallel-flow-distribution`, not read here).
7. **Place.** `frontiers-numbering-up/text.squeezed.txt`, read whole (391 lines of body).

## K3. Several reactions at once: which reactor, by the order of the wanted and the unwanted reaction (C1)

Source: MIT OpenCourseWare 10.37, Chemical and Biological Reaction Engineering, spring 2007, lectures 6 and 9
(`c1-mit-10-37-reaction-engineering`). Slide-like notes; several equations came through broken.

1. **What it does and its law.** Two ideal reactors: the plug-flow reactor (material moves through without
   mixing along its length; concentration starts high and falls) and the stirred tank (fully mixed; the whole
   content sits at the low outlet concentration).
   - Size: for reactions whose rate rises with concentration, the plug-flow reactor "is always a smaller reactor
     for a given conversion" (lines 1154 to 1156). Stirred tanks in series approach it: "Multiple CSTRs begin to
     approximate a single PFR" (lines 1191 to 1196). Where the rate first rises and then falls with conversion
     (self-accelerating reactions, heat-releasing reactions without cooling, product-inhibited ones), the smallest
     total is a stirred tank first and a plug-flow reactor after it (lines 1160 to 1163, 1214 to 1227).
   - Selectivity: with a wanted reaction of order a1 and an unwanted one of order a2 from the same feed, the ratio
     of their rates goes as concentration to the power (a1 - a2). "If a1 > a2, as CA increases, [selectivity]
     increases: favors PFR because CA starts at CAo then drops whereas CSTR concentrations are always at lower
     CA. If a1 < a2 ... CSTR favored. If a1 = a2 ... no dependence": no preference (lines 1228 to 1246).
     "For competing parallel reactions, selectivity for desired product can dominate the choice" over size.
   - A wanted product that reacts on to an unwanted one rises and then falls with residence time: there is a best
     time, and beyond it more reaction destroys product (lines 791 to 795). Yield = conversion times selectivity
     (lines 779 to 784), "especially important when A is expensive".
   - Reactor with separator and recycle: the target is the production rate, not conversion per pass. The
     correction sheet proves the limit: production from a stirred tank is greatest as the flow goes to infinity
     (the feed stays at its highest concentration), **but "in the limiting case of infinite flow rate, the
     concentration of B in the output solution is vanishingly small"** (lines 802 to 828): the separator and its
     purity limit are what set the practical optimum (lines 691 to 715).
2. **Sizes and conditions.** The notes give laws, not sizes. Conditions: ideal mixing patterns, constant density,
   one temperature.
3. **What it depends on.** Known reaction orders; the freedom to choose the mixing pattern.
4. **What it cannot do.** Optimising the gradient to zero "may not find an actual optima" when constraints bind
   (line 778): the optimum often sits on a limit (highest temperature, minimum purity).
5. **Place.** `c1-mit-10-37-reaction-engineering/text.squeezed.txt`, lines 688 to 833 and 1131 to 1292. Lectures
   1 to 5, 7, 8 and 10 to 25 (among them non-ideal mixing patterns, stability and multiple steady states,
   catalysis, transport limits) are on disk and were not read.

## K4. Debottlenecking a batch plant: find the limiting unit per product, improve in the order of cost (C5)

Source: Amaran, Sharda and Bury (The Dow Chemical Company), "Targeted incremental debottlenecking of batch process
plants", Winter Simulation Conference 2016 (`c5-wsc2016-dow-debottlenecking`).

1. **What it does.** A production target is turned into a month's schedule (target, product mix, batch sizes,
   assignment of batches to parallel trains and a sequence); at first the schedule overruns the month "because of
   current production bottlenecks"; improvements are then added until every train fits (lines 122 to 130).
   The plant is simulated event by event with fitted distributions of step times, because "process step
   variability" hides the bottleneck (lines 14 to 22, 81 to 86).
2. **The law.** "A piece of equipment that is used all of the time (100% utilization) is clearly the rate-limiting
   step ... Reducing the time in this equipment speeds up the overall process, and increases the utilizations in
   the other pieces of equipment as well" (lines 165 to 170). With several products the bottleneck is not one
   unit: it differs by product and, through variability, by batch (lines 182 to 197). The improvement is aimed at
   the most-produced product and sized to equalise: one unit's time for it was cut by 45 minutes "so that Product
   B would take as much time in Unit III as in the other Units" (lines 198 to 200). No more than that: the aim is
   to "meet the desired improvement goals but avoid wasteful or excessive investment" (lines 16 to 18).
3. **Improvements in four classes, in order of ease** (lines 206 to 230): type 1, "removing slack and uncovering
   hidden capacity" (for example waits for downstream equipment written into the control logic); type 2, upgrades
   to existing equipment and better planning and scheduling (number and size of batches, allocation to trains "to
   balance overall processing times across trains", a sequence that minimises waits, changeovers and cleaning);
   type 3, changes of operating policy (two steps done at once in one vessel; loading one train fully before the
   next, that is "conversion from parallel to sequential operation in the loading sub-process"); type 4, new
   equipment or trains.
4. **Shared resources.** Parallel trains share raw-material tanks, people and some operations; "required resources
   may be captured by a train making them unavailable and causing a delay in the other trains" (lines 104 to 114).
   An improvement at a shared step helps every train; a step that occupies two vessels at once (a batch waiting
   for the downstream vessel) counts against both (lines 172 to 181).
5. **Data rule.** "It is important to segregate the independent data from the dependent data to avoid double
   counting ... some wait times may only be a consequence of the processing times" (lines 141 to 144).
6. **Sizes and conditions.** Four parallel trains; utilisations of the limiting units "in the high 90s" on two
   trains and unclear on the other two (lines 183 to 187). Earlier work it cites raises throughput through larger
   batches: more cycles per batch on the limiting equipment, larger equipment reassigned to the limiting task, or
   new equipment (lines 54 to 61). Validating the simulation against history "is often a time-consuming step"
   (lines 161 to 164).
7. **Place.** `c5-wsc2016-dow-debottlenecking/text.squeezed.txt`, lines 1 to 230. The optimisation sub-step and
   the case results after line 230 were not read.

## K5. Layers of protection: independent layers multiply, and a layer's worth depends on how often it is tested (C10)

Source: Foord and others, "Applying the latest standard for functional safety, IEC 61511", IChemE Symposium Series
150, 2004 (`icheme-xviii-23-pfd`).

1. **What it does.** A hazard is guarded by several layers (the basic control system, alarms and the operator,
   an instrumented safety system, relief devices, physical barriers). Method (lines 127 to 141): find the risk
   from the process with its basic control; find the tolerable risk; the ratio is the risk reduction needed;
   subtract (divide out) what the other layers give; what remains is what the instrumented safety function must
   give, which fixes its integrity level.
2. **The law.** Two measures, for two kinds of function (lines 83 to 100):
   - a function called on rarely: accident rate = (demand frequency) times (probability of failure on demand).
     The measure is that probability, or its reciprocal, the risk reduction factor;
   - a function in continuous or frequent use: accident rate = its failure rate.
   - They are linked by testing: probability of failure on demand is about (failure rate times test interval) / 2.
     "To significantly reduce the accident rate below the failure rate of the function, the test frequency ...
     should be at least 2 and preferably [at least] 5 times the demand frequency."
   - "the importance of independence between layers and the implications of common cause issues between layers is
     emphasised" (lines 29 to 31): reduction factors may be multiplied only for layers that share no cause of
     failure.
3. **Sizes and conditions** (lines 152 to 170). Integrity levels for a function on demand: level 1, failure on
   demand between 1 in 10 and 1 in 100 (risk reduction 10 to 100); level 2, 100 to 1,000; level 3, 1,000 to
   10,000; level 4, 10,000 to 100,000. For continuous use, level 1 to 4 correspond to mean times to failure of 10
   to 100, 100 to 1,000, 1,000 to 10,000 and 10,000 to 100,000 years. The boundary between the two modes is set
   "at one demand per year", consistent with proof-test intervals of 3 to 6 months, "the shortest feasible"
   (lines 105 to 109). The basic control system may claim no more than a factor below level 1 (line 45).
   **Worked case** (lines 110 to 119): one function with a mean time to failure of 50 years guards two hazards. For
   the hazard that arises every two weeks it achieves level 1. Those frequent demands test it, so for the hazard
   that arises once in ten years its failure on demand is 0.04 / (2 x 50) = 4 in 10,000: level 3. "So what is the
   SIL achieved by the function? Clearly it is not unique."
4. **What it depends on.** Independent layers; a known demand rate ("difficult unless excellent records of all
   incidents are available", lines 145 to 146); regular proof tests, above all of "final elements such as
   shutdown valves", which dominate (lines 122 to 125).
5. **What it cannot do.** The model is one-dimensional: a safety system is taken only to lower the frequency of
   a hazard, not its size (lines 128 to 129). What risk is tolerable is not settled by the method (lines 139 to
   141).
6. **Place.** `icheme-xviii-23-pfd/text.squeezed.txt`, lines 1 to 170. The comparison of the three methods of
   setting levels and the examples after line 170 were not read. On disk and not read: the task-group report with
   its worked appendix on this analysis (`pslg-fuel-storage-lopa`), a regulator's page on control systems
   (`hse-comah-control-systems`).

## K6. Start-up and shut-down: a small share of operating life, most of the incidents (C9)

Sources: US Chemical Safety Board, "Safety Digest: CSB investigations of incidents during startups and shutdowns"
(`csb-startup-shutdown`); IChemE Safety Centre, "Safety Lore" issue 1, 2018 (`icheme-safety-lore-startups`).
Digests of investigations, not course texts.

1. **What it is.** "A startup is a planned series of steps to take a process from an idle, at rest, state to normal
   operation. A shutdown is the reverse sequence" (CSB lines 9 to 11). These periods "involve many non-routine
   procedures" and "can result in unexpected and unusual situations" (CSB lines 6 to 8).
2. **Sizes.** "a majority of process safety incidents occur during a plant startup, even though it represents only
   a small portion of the operating life"; incidents "occur five times more often during startup than during
   normal operations"; in refining "50 percent of process safety incidents occur during startups, shutdowns, and
   other events that infrequently occur" (CSB lines 14 to 20, 5 to 6). These are the digests' citations of
   industry studies, not measured here.
3. **Why** (IChemE lines 6 to 12). Start-up brings equipment from ambient to operating conditions: fast changes
   strain pipework and instruments; the operation is rare, so routine and competence are low; staffing is
   higher than normal, which raises the consequence.
4. **What the cases show.**
   - Leftover from an aborted attempt: twelve hours before the incident a start-up had been tried; partly reacted
     material was sent to a catch vessel, went on reacting and blocked the vent (CSB lines 24 to 37).
   - "Standby" that was not isolated: a column shut down five weeks earlier and "thought to be isolated" still
     held material and was heated by a leaking valve (CSB lines 47 to 55). Rule: do not rely on a single closed
     valve; isolate doubly or disconnect; "For equipment placed in 'standby mode' continue to monitor critical
     parameters" (CSB lines 116 to 123).
   - Restart after a change: after a control-system replacement the standard pre-start-up review was not applied,
     the equipment not tested or calibrated, the operators not trained on it (CSB lines 62 to 71).
   - Belief against the instrument: a shift leader "was convinced that the valves were closed", did not have them
     checked, and when the display showed them open "insisted that the reading was wrong" (IChemE lines 36 to 41).
     No log entry recorded the valve positions; the procedure "was used sometimes as a check list but no signature
     or approval was requested" (IChemE lines 46 to 49).
   - Normalised warnings: a unit with "a long history of flange leaks and occasional fires during start-up ...
     never investigated ... it became the new 'normal'" (IChemE lines 23 to 28).
5. **The rules drawn** (CSB lines 76 to 111, 144 to 148; IChemE lines 66 to 98). Written procedures for start-up
   after an emergency shut-down; a pre-start-up safety review, completed; procedures "in checklist format and
   signed off at each step", detailed enough to prevent wrong valve positions; every critical device verified in
   its position before the start; a formal review of any change that is not a like-for-like replacement, and of
   any operational variance during start-up; newly installed controls calibrated and tested before use; "Critical
   safety devices must not be bypassed during troubleshooting"; a stop-work provision that sends the decision
   upward "when safe opening conditions ... cannot be verified"; refresher training "best carried out just before
   start-up" because start-ups are rare; experienced people present; the status recorded in the log and checked at
   shift change; anomalies investigated at once, not lived with.
6. **What they do not give.** No sequencing method and no course-level theory: no open course notes were found
   (helper B's list, second table). The standard guidance book is sold, not open.
7. **Place.** Both texts read whole (154 and 100 lines).

## K7. Hand-over between shifts: the risk is two different pictures of the same state (C16)

Source: UK Health and Safety Executive, human factors inspection guidance, common topic 3, "Safety critical
communications" (`hse-common3-handover`; Open Government Licence).

1. **What it says.** "Effective communication is important ... when a task and its associated responsibilities are
   handed over to another person or work team" (lines 16 to 17). What goes wrong: missing, unnecessary, inaccurate
   or variable information, misunderstandings, "Failing to carry forward information over successive shifts"
   (lines 22 to 29).
2. **The law.** "Miscommunications and misunderstandings are most likely to occur when the parties communicating
   have a different understanding of the current state of the process. More time will be needed to communicate
   when such differing 'mental pictures' exist" (lines 30 to 32).
3. **Where the risk is highest** (lines 49 to 54): maintenance that continues across a shift change; when safety
   systems have been overridden; during deviations from normal working; after a long absence; between experienced
   and inexperienced staff.
4. **What an effective hand-over is** (lines 55 to 74): face to face; two-way, "with both participants taking joint
   responsibility", by spoken and written means, "based on a pre-determined analysis of the information needs of
   incoming staff"; given as much time as it needs. Specify the key information; cut the unnecessary; repeat the
   key information in two media; logs and displays designed from what the incoming operator needs "to update
   their 'mental model' of plant status"; more reliance on writing when shifts are long. And the structural
   remedy: "Where possible, plan maintenance work to be completed within one shift, thereby eliminating the risk".
5. **Sizes.** None given. The guidance cites a literature review of shift hand-over (not fetched).
6. **Place.** `hse-common3-handover/text.squeezed.txt`, read whole (127 lines). On disk and not read: the
   regulator's page on shift hand-over (`hse-shift-handover-page`), a vendor paper on batch control
   (`copadata-batch-control`). No open teaching text on batch records was found.

## K8. A catalyst that loses activity: time scales, what is reversible, and the choice at the end of a cycle (C16)

Source: Argyle and Bartholomew, "Heterogeneous catalyst deactivation and regeneration: a review", Catalysts 2015,
CC BY (`catalyst-deactivation-review`).

1. **What it says.** "it is inevitable that all catalysts will decay" (line 32). Six mechanisms in three families,
   chemical, mechanical and thermal: poisoning (a species binds to the active sites), fouling (deposits cover the
   surface and block pores), thermal degradation (loss of active surface), loss of the active phase as vapour,
   reactions that turn the active phase into an inactive one, and attrition or crushing (lines 70 to 94).
2. **Sizes.** Time scales "vary considerably": "in the case of cracking catalysts, catalyst mortality may be on
   the order of seconds, while in ammonia synthesis the iron catalyst may last for 5-10 years" (lines 29 to 32).
   Normally decay is slow; "process upsets or poorly designed hardware can bring about catastrophic failure":
   operating outside a critical ratio can plug and pulverise a catalyst bed "all within a few hours" (lines 34 to
   39). Cost of replacement and shut-down: "billions of dollars per year" (lines 28 to 29).
3. **The law of the cycle** (lines 2378 to 2396). When activity has fallen to a critical level there are four
   choices: restore it, use the catalyst elsewhere, reclaim its valuable components, discard it. "The ability to
   reactivate a catalyst depends upon the reversibility of the deactivation process": deposits of carbon are
   "relatively easily reversed"; loss of surface by heat "is generally irreversible"; some poisons can be removed
   selectively, "others cannot be removed without further deactivating or destroying the catalyst". "The decision
   to regenerate/recycle or discard the entire catalyst depends largely on the rate of deactivation. If
   deactivation is very rapid ... repeated or continuous regeneration becomes an economic necessity."
4. **What it depends on.** Knowing which mechanism is at work (the remedy differs by mechanism); operation held
   inside the limits that prevent the fast, catastrophic forms.
5. **What it cannot do.** Regeneration itself can damage: one tabulated case names "thermal degradation of
   catalyst during regeneration" (lines 2441 to 2444).
6. **Place.** `catalyst-deactivation-review/text.squeezed.txt`, lines 26 to 95 and 2377 to 2486. Not read: the
   mechanisms in detail (lines 95 to 1682), prevention (1683 to 2376), the rest of regeneration and the case
   studies (2487 to 3257). The tabulated regeneration conditions were passed over.

## K9. Steps run in sequence without isolating what is between them: the whole sequence is one design (C4)

Source: Lövei and others, "Continuous flow synthesis of heterocyclic scaffolds. Design principles of multistep
systems: a review" (`lovei-multistep-flow-design`). A short review from one laboratory's experience. Read for the
planning logic; its chemistry is not recorded.

1. **The law.** "As the intermediates are not purified and isolated at the end of each step, all reaction steps
   have to be designed to be compatible with the whole sequence" (lines 117 to 119): "every single reaction
   parameter, chemical transformation and flow equipment should be taken into account".
2. **What follows.**
   - One medium for every step is sought first; a step that "specifically required" one medium made the authors
     change an earlier step to the same one "in order to simplify the whole sequence" (lines 63 to 71).
   - What an earlier step leaves in the stream must be taken out before a later step it would disturb: a simple
     buffer vessel between the steps did it; "other researchers tended to avoid the problem ... and conduct
     [that step] as the last step" (lines 137 to 141).
   - **Joining can be better than the parts:** intermediates that decomposed during purification were passed
     straight on, and "the outcome of the multistep system was better than the overall yield of the single steps"
     (lines 120 to 124).
   - **Joining can be worse than the parts:** fed from the previous step's stream, a later step gave "poorer
     results ... compared to the same reaction conducted as an isolated step", because something that used to
     happen while the material waited in a flask (pre-mixing) no longer happened. The remedy was an added mixing
     element: "this modification increased the number of steps (which contributes to complexity adversely), [but]
     was advantageous in context of the whole process" (lines 126 to 136).
   - Each step is optimised separately first, then the steps are connected and the connections are what is
     debugged (lines 137 to 138).
3. **Sizes.** None given beyond counts of steps (three).
4. **What it cannot do.** Unexpected solids from short-lived intermediates "cannot be explored beforehand"; the
   system must be "carefully monitored" (lines 65 to 68). Hold points and the choice of where to isolate, as
   practised at production scale, are not in this text: two fuller reviews answered with a bot check (helper B's
   list) and the course lecture of the earlier round needs a sign-in. **This item (C4) is only partly recovered.**
5. **Place.** `lovei-multistep-flow-design/text.squeezed.txt`, lines 1 to 159 (the body, whole).

## K10. Systematic process design as taught: what the standard graduate text covers (C2: not recovered)

Source: Biegler, "Systematic methods of process synthesis and design", a deck of November 2008 about the textbook
of the same name (`c2-biegler-design-slides`; 197 lines, read whole). **The book itself was not found in any open
copy** (helper A: no deposit at its university; other catalogues hold no full text). The deck gives its outline
only:

- A flowsheet is built by "rule-based hierarchies" ("reflect decisions that lead to state-of-the-art continuous
  processes") and evaluated first with "shortcut models and linear mass balances" to see the interactions, then
  with detailed simulation "==> what additional information is gained" (lines 47 to 62).
- Three synthesis sub-problems, each with a picture that shows the trade-off: energy integration (the composite
  curves: "widely effective tool - easy to teach"); separation sequencing ("combinatorics vs. models"); reactor
  networks ("attainable regions": "new insights on networks ... limited by visualization") (lines 93 to 131).
- "All of these can be represented and solved as Optimization Problems": "best designs, not just feasible designs",
  beyond what pictures can show, and integrating the sub-systems (energy, separation, reaction) that the pictures
  treat apart (lines 132 to 143). An optimal heat-integrated flowsheet "Cannot be obtained with insights and
  graphical methods" (lines 171 to 173).
- Sizes: design by optimisation takes "1 hr vs. up to 2 weeks of case studies to get same design"; simulation
  tools gained "4-6 orders of magnitude speedup in 20 years", "about three orders of magnitude due to solution
  algorithms" (lines 74 to 81). "Lower level decisions ... handled by optimizer; higher level decisions handled by
  process engineer, but can easily be misused" (lines 88 to 90).

Heuristics for process synthesis, the onion model, separation sequencing and reactor networks as laws with sizes
therefore remain **not recovered**. A second lecture that includes the onion diagram is on disk and not read
(`c8-nptel-103107094-lecture2`).

## K11. The control structure of a complete plant: what to hold constant, where the production rate is set, and why layers of simple loops (C3; entry of the reading successor)

Sources: Skogestad 2004, the full procedure (`c3-skogestad-cce2004-complete-plants`, "paper"); the 2019 short
course, parts 1, 5 and 7 (`c3-thailand19-course1`, `-course5`, `-course7-kaistha`). Places are line numbers of
`text.squeezed.txt` in each folder. The course parts are slides: their drawings are not in the text.

1. **The problem.** "A chemical plant may have thousands of measurements and control loops." The control system is
   divided into layers "separated by time scale": scheduling (weeks), site-wide optimisation (days), local
   optimisation (hours), supervisory control (minutes), regulatory control (seconds). "The layers are linked by
   the controlled variables, whereby the setpoints are computed by the upper layer and implemented by the lower
   layer" (paper, lines 18 to 36). The structural decisions (what to control, what to measure, what to pair with
   what) "are in most cases made in an ad hoc fashion" (lines 7 to 9).
2. **Why not one controller for everything** (paper, lines 162 to 173; course 1, lines 215 to 239). A single
   optimising controller "that stabilizes the process and at the same time perfectly coordinates all the
   manipulated variables" is "not the best, even with tomorrows computing power. One fundamental reason is the
   cost of modeling and tuning this controller", against a hierarchy that works "without much need for models".
   The course lists the central optimiser's faults: "Model not available; Optimization complex; Not robust
   (difficult to handle uncertainty); Slow response time", and observes: "Most (all?) large-scale engineering
   systems are controlled using hierarchies of quite simple controllers ... 100's of loops ... on-off +
   PI-control + nonlinear fixes + some feedforward. Same in biological systems".
3. **The procedure** (paper, Table 1 and lines 61 to 72). Top-down: (1) state the objective as one scalar cost J
   with constraints; (2) count the degrees of freedom and optimise for the expected disturbances; (3) choose the
   primary controlled variables; (4) decide where the production rate is set. Bottom-up: (5) the regulatory
   layer; (6) the supervisory layer; (7) the optimisation layer; (8) validation. It "is generally iterative".
4. **The law of degrees of freedom** (paper, lines 193 to 235; course 1, lines 301 to 328). Steady-state degrees of
   freedom = adjustable inputs, minus inputs with no steady-state effect, minus variables that must be held but
   have no steady-state effect (liquid levels). Example: 11 inputs, 4 levels, 7 degrees. "No. of primary
   [controlled variables] = No. of steady-state DOFs." "If a manipulated variable saturates, then it is
   effectively lost as a degree of freedom." Too few: add equipment (a bypass, a surge tank).
5. **What to hold constant** (paper, lines 241 to 324; course 1, lines 359 to 414, 681 to 721).
   - First the **active constraints**: the limits at which the optimum sits.
   - For the degrees of freedom left over, a **self-optimising variable**: one for which "a constant setpoint
     policy results in an acceptable loss L (without the need to reoptimize when disturbances occur)", with
     L = J(u, d) - J_opt(d). "The main issue here is not to find the optimal setpoints, but rather to find the
     right variables to keep constant." Requirements: its optimal value is insensitive to disturbances; it is
     easy to measure and control; it is sensitive to the inputs (equivalently the optimum is flat in it); several
     such variables are independent. The local rule: maximise the smallest singular value of the scaled gain
     from inputs to the candidate variables. The course's picture: a marathon runner holds heart rate constant,
     not speed and not distance to the leader.
   - "NEVER try to control a variable that reaches max or min at the optimum ... never try to control directly
     the cost J": a setpoint below the minimum is infeasible, one above it forces non-optimal operation.
   - The stated aim: "Move optimization into control layer" (course 1, line 367).
6. **Back-off from a hard limit** (course 1, lines 598 to 655). A limit that may never be crossed needs a setpoint
   set back by the measurement bias plus the largest dynamic control error; a limit where only the average
   matters needs only the bias. Example: purity at least 95 %, bias 1 %, control error 2 %: setpoint 98 %; if the
   product goes to a large mixing tank, 96 %, "because it averages out". "Squeeze and shift": reduce the
   variance, then move the setpoint towards the limit. At a bottleneck the back-off is lost production.
7. **Where the production rate is set, and inventory control around it** (paper, lines 294 to 402).
   - Inventory (level) is held "using the outflow downstream of the location where the production rate is set,
     and using the inflow upstream of this location".
   - As the feed is raised, some internal flow reaches its maximum "and becomes a bottleneck", and a degree of
     freedom is lost. The options are all poor: back off (a loss); use the feed rate to take over the lost task
     ("a very 'slow' loop dynamically because of long physical distance"); add a surge tank; re-assign every
     level loop upstream. Hence the rule: "Identify the main bottleneck in the plant by optimizing the operation
     with the feedrate as a degree of freedom ... Set the production rate at this location." If the bottleneck
     moves to another unit, "reassignment of level loops is probably unavoidable".
   - The course's case (part 7, lines 301 to 366, 537 to 540): throughput set at the fresh feed with the
     bottleneck elsewhere gives a "Long Loop, Large" back-off; set at the bottleneck, "Negligible back-off". In
     its worked plant the structure with the rate set at the bottleneck feed is "self regulatory" and the one
     with it at the fresh feed shows "overfeeding infeasibility"; the slide gives 174 kmol/h as the nominal
     maximum and 136 and 147.3 kmol/h for the two structures (which figure belongs to which is not legible in
     the text).
   - **Recycle** (part 7, lines 111 to 117, 155 to 163, 217 to 222; paper, lines 389 to 394, 706 to 713). "Fixing the
     fresh feed rate of a recycled component is NOT a good idea. Possibility of overfeeding induced instability":
     the recycle rate rises steeply with the fresh feed ("snowballing") and beyond a point there are "no feasible
     steady states". "Configure control structure to transform recycle rate variability out of the recycle loop."
     "Every component must find a way out or get consumed"; "Plantwide balances close slowly due to recycle". A
     purge is needed for trace components "that have no 'natural' way out".
   - **Where variability is put** (part 7, lines 96 to 109): surge levels are regulated loosely, "for filtering out
     flow transients"; energy inventories tightly (safety); product quality tightly; production rate "often
     'loose' is OK"; circulation in a recycle loop regulated "to avoid large drifts".
8. **The regulatory layer** (paper, lines 403 to 461). Single loops of "low complexity"; its aim is to "stabilize"
   in an extended sense: unstable modes and slow drift. A good secondary variable is easy to measure, has a
   direct, fast and strong response to an input, detects the unstable mode quickly, and sits "close downstream of
   an important disturbance". Inputs that may saturate are avoided here. "no degrees of freedom are lost as the
   setpoints ... remain degrees of freedom for the layer above"; the course adds that stabilisation "uses up
   part of the time window" (course 1, lines 197 to 201).
9. **The law that layering costs nothing, and when it does** (paper, lines 596 to 684). Closing a lower-layer loop
   "introduces no new control limitations" provided (1) its setpoints are available to the next layer, (2) its
   measurements are available to the next layer, (3) its controller is stable and has no inverse response of
   its own. Loss enters through (A) improper pairing (a pairing whose steady-state relative gain is negative
   puts an inverse response into the remaining system once the inner loop is closed with integral action) and
   (B) an inner loop that passes on a disturbance the outer variable did not feel before.
10. **A count of complexity** (paper, lines 531 to 591). Structural complexity = measurements + manipulators + blocks
    + tunable elements. With n inputs and n outputs a full multivariable controller has n squared elements,
    n single loops have n. Start low and raise it until the plant is stabilised.
11. **The supervisory layer: single loops or one multivariable controller** (paper, lines 539 to 609, 354 to 380).
    Single loops: tuned on line, no model, "easy to fix and change"; but pairing must be chosen, some
    performance is lost, and "complicated logic [is] required for reconfiguration when active constraints move".
    One multivariable controller with constraints: coordinated, smooth switching; but it needs a dynamic model,
    is "more sensitive to uncertainty", "less transparent", and "Everything goes down at the same time". At the
    bottom of the hierarchy such controllers "are usually avoided", their "sensitivity to errors and failures is
    quite unpredictable"; placed on top of fixed single loops, the loops are "a back-up if [it] fails".
12. **The optimising layer** (paper, lines 616 to 637). It recomputes setpoints "about every hour or so" and "is
    costly in the sense that it requires a detailed steady-state computer model to be maintained and
    continuously updated. If the active constraints do not change, and we are able to find good self-optimizing
    controlled variables, then RTO gives little benefit and should not be used."
13. **Sizes.** "30% of investment costs are typically for instrumentation and control" (course 1, line 96). Regions
    of operation by which constraints are active: at most 2 to the power of the number of constraints; in the
    two-column example 5 constraints give 32, then 16 (one always active), 15, and "in practice 8" (course 1,
    lines 549 to 563); "only neighboring switches need to be considered, that is, only one constraint is
    changing" (course 5, lines 349 to 351). Designing at a given feed maximises profit per unit of feed; operating
    with the feed free raises it until the marginal profit is zero, so profit per unit of feed in operation is
    below the design figure (paper, lines 686 to 699).
14. **What it depends on.** A steady-state model good enough to find the active constraints ("A good engineer can
    often guess" them, course 1, line 298); a scalar cost; time scales that separate the layers.
15. **What it cannot do.** The author: "There are many outstanding research issues related to filling in more
    detailed procedures ... In particular this applies to the bottom-up part ... more work is needed in order to
    understand how to decompose and coordinate the layers" (paper, lines 751 to 757). Finding the optimal
    controller of a given complexity is "non-convex and very difficult numerically" (lines 577 to 579). The
    singular-value rule "is a local analysis" (lines 320 to 324).
16. **Place.** Paper: lines 1 to 758 (all; not the reference list). Course 1: lines 1 to 722 (all). Course 7: lines
    1 to 541 (all). Course 5: see K12.

## K12. When a limit becomes active: switching by simple elements, and a priority order of what is given up (C3; entry of the reading successor)

Source: the 2019 short course, part 5 (`c3-thailand19-course5`, slides headed "Part 6: Advanced/supervisory
control layer"), lines of `text.squeezed.txt`.

1. **The priority list** (lines 353 to 358). P1: limits on inputs ("can never be violated"). P2: limits on
   controlled variables ("may sometimes be given up"). P3: equality targets ("may often be given up"). P4: the
   desired throughput ("give up when reach bottleneck"). P5: the self-optimising variables ("can be given up").
2. **The pairing rule that makes most switches need nothing** (lines 362 to 368, 499 to 508). "Pair a manipulated
   variable that is likely to saturate with a low-priority controlled variable (can be given up)." Then, when
   the input saturates: "Do nothing. Why? Because control of this [variable] should be given up anyway."
3. **Three kinds of switch** (lines 370 to 487).
   - Output to output: one input, several controlled variables; one controller per variable and a selector
     (smallest or largest) on their outputs.
   - Input to input, when the first input saturates and a second must take over. Three ways: split range (one
     controller, its output range divided between the inputs; "no back-off"); several controllers with different
     setpoints (between the setpoints the variable drifts); valve position control (the second input keeps the
     first away from its limit: "No change in control of [the variable]", but "Backoff ... and control ... can be
     slow"; resting value for example 95 % of full opening).
   - Input to output: covered by the pairing rule, or else by an input-to-input switch.
4. **The procedure** (lines 302 to 311). Define all the constraints; identify the relevant combinations of active
   constraints and the switches between them; propose a structure for the nominal point; propose the switching
   schemes; design controllers for all cases.
5. **The other simple elements.**
   - Cascade (lines 55 to 86, 116 to 135): the outer controller's output is the inner controller's setpoint.
     It helps when the inner variable responds much sooner, when important disturbances reach it first, or when
     the inner part is nonlinear. "Not always helpful ... y2 must be closely related to y1." The fast inner loop
     is tuned first. In the example (a delay of 100 s) the disturbance response is "much better"; following a
     change of setpoint is slightly worse (closed-loop time constant 105 against 100).
   - Ratio with trim (lines 144 to 164): hold the ratio of two feeds (a response to a measured disturbance), and
     let a slower loop on the result adjust the ratio: "Use recipe ..., but adjust ratio if result is not as
     desired".
   - An extra fast input (lines 869 to 926): a small, fast input does the control; a slow, large one returns it
     to its "ideal resting value" (for example 5 %).
6. **Rules as the course states them** (lines 551 to 570, 660 to 667, 942 to 949). Control active constraints. The
   throughput setter "should be located close to bottleneck. Reason: Avoid 'long loop' (and resulting backoff)";
   the bottleneck is the "Last constraint to be reached as we increase throughput". "Never do inventory control
   across [the throughput setter's] location." A change of price "must be handled by 'feed forward'" because it
   does "not affect the process". The optimising layer is not needed when a change of active constraints can be
   seen easily and each region has its self-optimising variables.
7. **Sizes.** The two-column example lists 15 combinations of its four switchable constraints; one structure with
   selectors handles most; three combinations are "NOT handled" (two limits in the same unit make it the
   bottleneck) (lines 815 to 830).
8. **What it cannot do.** Single loops with selectors need "complicated logic" when many constraints move (K11,
   item 11); each of the three input-to-input methods has a stated cost (item 3).
9. **Place.** `c3-thailand19-course5/text.squeezed.txt`, lines 1 to 951 (all).

## K2, added: finding the blocked one among parallel reactors with two sensors (C7; entry of the reading successor)

Source: Tonomura and others 2019 (`mdpi-parallel-flow-distribution`), lines of `text.squeezed.txt`. Read for the
flow distribution and the monitoring only. The passages on the reaction itself and how it was run were passed
over and nothing of them is recorded.

1. **Why not a sensor and a valve on every reactor.** "Use of multiple sensors and actuators makes it possible to
   control the flow rate to each [reactor], but leads to a complicated system which would cause various problems
   during operation"; with more reactors, "A large number of controllers and sensors are not realistic in terms
   of cost and maintenance" (lines 38 to 43, 172 to 180).
2. **Three kinds of distributor** (lines 163 to 186). Bifurcation: only for 2 to the n reactors. Manifold: any
   number, equal flow by channel resistances, a blocked reactor found only with a sensor at every reactor.
   Split-and-recombine: channels that divide and join again; equal flow by channel resistances, and a blocked
   reactor identified "by using two sensors".
3. **The law** (lines 187 to 206, 255 to 319). When one reactor blocks, flow and pressure change everywhere in the
   distributor. The changes at two measuring points form a vector whose direction depends on which reactor is
   blocked (the "pressure change diagram": one line per reactor). "if the distance between two lines ... is
   short, this will lead to misdiagnosis". The design problem: choose the two sensor places and every channel
   resistance so that the largest cosine between the vectors of any two reactors is smallest, subject to equal
   flow in the normal state (within a tolerance), bounds on the resistances, a floor on the size of each vector
   and a ceiling on the total pressure drop. The model is a network of linear resistances ("analogous to
   electrical resistance networks"), its use confirmed by flow simulation; entrance, exit, branching and merging
   losses are taken as negligible.
4. **Sizes and conditions** (lines 321 to 340, 405 to 461). Five reactors; a distributor of 27 channels and 16
   joints; two pressure sensors. A blocked reactor is modelled as 10,000 times the normal resistance; each
   vector at least 10 kPa; total pressure drop at most 260 kPa. Flow through the distributor alone: 1.00, 1.01,
   1.00, 1.01, 0.99 of the mean (under 2 % between largest and smallest); with the reactors running, under 5 %,
   stable for over one hour. Each artificially blocked reactor (a closed valve behind it) was identified.
   When one is blocked the others' flow rises, most in its neighbours, and their yield falls "because the
   reaction time was shortened".
5. **What it depends on.** Flow in the linear range; channel resistances that can be made to design (here by tube
   length, each tube measured first); one reactor blocked at a time (the formulation is for a single blockage).
6. **What it cannot do.** It detects and names the blocked reactor; it does not restore equal flow. Tested with
   five reactors, artificial blockage, one hour.
7. **Place.** `mdpi-parallel-flow-distribution/text.squeezed.txt`, lines 30 to 50, 163 to 340, 396 to 475.

## K13. Layers of protection, worked through for one hazard: every figure in the sum is a claim that must be kept true in operation (C10; entry of the second reading successor, 8 December)

Source: Buncefield Standards Task Group, "Safety and environmental standards for fuel storage sites", final
report, July 2007, 118 pages (`pslg-fuel-storage-lopa`; the folder name says PSLG, the text is the BSTG report).
Lines of `text.squeezed.txt`. Read whole (lines 1 to 4758). Level: regulator and industry guidance. The sections
on containment walls, firewater and firefighting (lines 1411 to 1804, 2354 to 2570) hold civil and emergency
detail and are not written up. K5 has the general law; this entry has the worked case and what the report adds.

1. **The method, as five stages** (lines 778 to 791; described again at 3422 to 3521). Identify the event
   sequences that lead to the hazard and estimate the frequency of each initiating event; identify the
   protection layers "capable of independently preventing each" initiating event and give each a probability of
   failure on demand; apply conditional modifiers (the chance that the released hazard does harm); calculate the
   mitigated likelihood and compare it with the site's risk tolerance criterion; if it is greater, consider
   further reduction. It "uses order of magnitude assumptions" (line 3425).
2. **The law** (lines 3386 to 3389, 3504 to 3509). Likelihood = (product of the conditional modifiers) x the sum,
   over initiating events, of (event frequency x the failure probabilities of the layers that apply to that
   event). A layer counts only for the events it is independent of: in the example the third event is the failure
   of the level gauge itself, so the layer built on that gauge is left out of its term.
   Definition of a layer (lines 3493 to 3497): "a device, system or action that is capable of preventing a
   scenario from proceeding to its undesired consequence, independent of the initiating event or the action of
   any other layer of protection associated with the scenario. The effectiveness and independence of an IPL must
   be auditable."
3. **The worked case and its sizes** (lines 3137 to 3420). One tank of three on a depot; one transfer a week
   into each (52 a year), about 12 hours each; levels logged every hour; 40 minutes between the independent
   high-high alarm and overfill; the alarm response takes 30 minutes at worst and needs no diagnosis.
   - Initiating event 1, a wrong calculation of free capacity: 52 fills x an error rate of 1 in 100 x 0.1 that
     the cross-checks miss it = 0.052 a year (lines 3252 to 3270).
   - Event 2, the wrong tank lined up when one of the other two was meant: (52 x 2) x 1 in 1,000 x 0.5 (the tank
     is already at a high level) x 0.1 (missed by the independent operator's cross-check) = 0.0052 a year
     (lines 3272 to 3293).
   - Event 3, the gauge fails toward danger at the particular times that matter and stays undetected by the
     daily, start-of-transfer and hourly checks: 0.0006 a year, from a failure-modes study (lines 3294 to 3310).
   - Layer 1, the gauge's own alarms followed by operator action: failure on demand 0.1. A reminder alarm set by
     the operator on the same gauge adds nothing counted: "there is a common mode of failure for them" (lines
     3316 to 3331; also 916 to 920: such prompts "do not add significantly to the overall integrity").
   - Layer 2, an independent float switch and alarm with operator response: the hardware 0.007 (full functional
     test every six months), the operator 0.01 (simple action, more than one competent operator present);
     together (1 - 0.007) x 0.01 + 0.007 = 0.017 (lines 3332 to 3347).
   - Conditional modifiers: overflow goes unseen 0.4; an ignition source is found 0.3; people are near 0.05;
     they die 0.8 (lines 3354 to 3381).
   - Result: 0.4 x 0.3 x 0.05 x 0.8 x {0.052 x 0.1 x 0.017 + 0.0052 x 0.1 x 0.017 + 0.0006 x 0.017} = 5.1 in
     10 million a year, "1 in 2 million years", against a criterion of 1 in a million: "broadly acceptable".
   - The second case, with an automatic shut-down valve as layer 2 (lines 3792 to 3819): result 2.3 in 10
     million a year, with the unseen-overflow modifier at 0.6. The table's columns came through mixed; the
     stated result is reproduced with 0.005 for layer 2 on all three events (this session's arithmetic, not a
     line of the text).
4. **Human reliability figures the report collects** (lines 3522 to 3556). Operator response to an alarm: the
   standard's "typical" 0.1, with no basis given; 0.1 with 10 minutes to respond and 0.01 with 40 minutes ("the
   longer the time available for action, the lower the PFD given for human action"); 0.01 to 0.1 in two other
   guides, 0.01 the floor. A routine task: 1 in 100 to 1 in 10,000. From the nuclear handbook of 1983: 1 in
   10,000 for a single panel operator, 1 in 100,000 for two independent operators, 6 in 100,000 for two
   "without complete independence".
5. **What the figures depend on** (lines 3557 to 3790; 792 to 801). Table 3 lists, for every value, the
   practices it rests on, and closes: for the system "to operate at the appropriate SIL it is essential that
   the following conditions are met at all times while any tank is being filled" (sixteen conditions: the
   hourly log, the dip before each transfer, yearly external audit, written alarm responses, the six-monthly
   functional test, several competent operators present, and so on). "operators must be able to justify each
   and every claim and data used". A layer below level 1 may still be claimed for "a risk reduction of up to a
   factor of 10" (lines 728 to 732).
6. **Where the multiplication fails.**
   - Common cause (lines 3348 to 3352): "The example does not provide diversity of response as both IPLs are
     dependent on operators ... there may be common-cause failure, such as a major distraction that affects the
     whole site." And: "To avoid common mode failures extreme care should be taken when claiming high
     reliability and diversity, particularly for multiple human interventions" (lines 427 to 429).
   - Errors grow with the number of critical manual steps (lines 757 to 760): of ten operator actions in a
     fill, "Some of these actions are checks and hence improve safety; some however are actions critical to
     safety. The probability of human error increases in proportion to the number of critical actions required".
   - A protection that is rarely called can be dead without anyone knowing (lines 826 to 837, 1125 to 1139):
     two-state detectors "may be inactive for long periods and may develop unrevealed faults. Such faults cause
     the system to fail to danger when required to operate." Hence the proof test, "end to end", from the
     detector to the valve, its interval computed from the failure rate and the failure probability needed.
     The incident behind the report (lines 457 to 461): the gauge showed a static level while about 550 cubic
     metres an hour flowed in.
   - The criterion is for one person's risk from a whole undertaking, not for one scenario, and not for events
     with several deaths; "There are currently no recognised single-event tolerability criteria" (lines 3461
     to 3481).
7. **Margins sized from response time** (lines 848 to 1034; worked in lines 3821 to 3991). Four levels in a
   tank, from the top: the overfill level; the high-high alarm (an independent sensor); the high alarm (from the
   gauge); the normal fill level. "In all cases, the spacing should be directly related to the response time
   required to detect, diagnose and act". Spacing = filling rate x response time. Worked: a trip with 2 minutes
   to full stop at 1,200 cubic metres an hour is 40 cubic metres, 0.08 m of height; 5 minutes for the high
   alarm is 0.2 m; a company without a trip uses a measured 10 minutes for every gap, 0.4 m each. At the last
   gap the earlier response is assumed to have failed, and "The remote and automatic systems must now be
   assumed to have failed - even if they appear to be working" (lines 995 to 1003, 1031 to 1032). The high
   alarm "is NOT used to control routine filling": filling stops before it sounds (lines 904 to 905). The time
   estimate is a walk-through of the task plus an allowance for "uncertainty, hesitation or communications
   problems" (lines 951 to 956).
8. **Measuring whether the layers are still alive** (lines 2143 to 2186, 2303 to 2332; worked in lines 4107 to
   4487). A lagging indicator counts failures of a control's outcome (the tank filled above its limit); a
   leading indicator counts whether the actions the control depends on were done (checks before transfer done
   correctly; inspections done to schedule). Six stages; for each control: its outcome, one lagging indicator,
   its critical elements, leading indicators on those. Which elements: those that "must be undertaken correctly
   on each and every occasion", those "liable to deterioration over time", those done most often (lines 4225 to
   4231). Report by exception: "As success should be the normal outcome then choosing a negative metric guards
   against being swamped by data" (lines 4211 to 4215). The reason given: injury rates "were not predictive of
   process safety performance" at the refineries reviewed; audits are "too infrequent to detect rapid change"
   or check that systems exist, not that they deliver; failures after a major incident "frequently surprise
   senior managers, who believed the controls were functioning as designed" (lines 2160 to 2186).
9. **What it cannot do.** The report says of its own example that it "does not present a model solution"; the
   numbers "are for illustration only" (lines 3113 to 3125). The modifiers are "a simplified way of considering
   likelihood"; near the criterion a fault tree is needed (lines 3382 to 3385). No figure is given for how often
   the claimed conditions of item 5 are in fact kept.
10. **Place.** `pslg-fuel-storage-lopa/text.squeezed.txt`: the method, lines 763 to 801 and 3422 to 3556; the
    worked case, 3108 to 3420 and 3792 to 3819; Table 3, 3557 to 3790; tank levels, 848 to 1034 and 3821 to
    3991; indicators, 2143 to 2332 and 4107 to 4487.

## K7, added: a transfer between two parties, and what a hand-over must carry (C16; entry of the second reading successor)

Source: the same report (`pslg-fuel-storage-lopa`), lines of `text.squeezed.txt`.

1. **The receiver holds the stop** (lines 733 to 735, 1173 to 1177, 1382). "Shut down of product flow to prevent
   an overfilling should not depend solely upon systems or operators at a remote location. The receiving site
   must have ultimate control of tank filling by local systems and valves." The receiver "positively confirm[s]"
   before the start that it can receive safely and that it can start an emergency shut-down, and "retains
   primacy in a decision to cease the transfer at any time".
2. **An agreement in three stages** (lines 1216 to 1266). Stage 1: a short written description shared by
   sender and receiver (batch number, grade in agreed terms, amount with units, expected rates, start and end
   times, abnormal conditions, the named sender and named receiver, the receiving tanks, how the receiver stops
   the flow); the receiver signs and returns it. Stage 2: a direct spoken confirmation of the key details to a
   set protocol, with the receiver's clearance to start. Stage 3: a procedure for significant change during the
   transfer, written down by both parties. It applies where one party controls the supply and another the
   receiving tanks, also inside one business (lines 1206 to 1212).
3. **Checks during the transfer** (lines 1343 to 1371). A first check after about 15 to 20 minutes that the
   movement is the expected one, confirmed back to the sender; if not, "an abnormal situation". Then checks at
   set periods within set tolerances, "necessary to check that the 'mental model' is correct or if there has
   been an unexpected change (eg ... a measurement error due to a stuck instrument)". The sender stops when an
   expected confirmation (of a change of tank) does not come (lines 1317 to 1319). A physical tour of the site
   to set routes, for instance four times in 24 hours (lines 1394 to 1400).
4. **Hand-over between shifts** (lines 1997 to 2064). The alert review found that some sites "relied on
   event-type logs or unstructured logs that did not clearly specify the type of information that needed to be
   communicated". The standard: specify what must be told, by position (movements under way and planned,
   control systems bypassed, equipment out of use, permits, isolations in force, trips defeated, alarms raised
   and actions taken, modifications, people on site); structured logs, "aiming to cut out unnecessary
   information"; carry forward what lasts over several shifts; time for it, preparation included; key
   information "both verbally and in writing"; two-way, "the recipient asking for confirmation, repetition,
   clarification". Liable to problems: maintenance that runs over a shift change, deviations from normal
   working, return after a long absence, hand-over between experienced and inexperienced staff.
5. **Work given to contractors** (lines 2084 to 2142). The operator stays an "intelligent customer": it keeps
   "adequate technical competence to judge whether, and ensure that, work is done to the required quality and
   safety", and enough expertise "to recognise when technical questions need answering, and to judge the
   adequacy of the responses". Loss of memory comes by staff turnover, by information not recorded or not
   archived (above all the as-built design as it changes), and by information that exists and is not known to
   exist.
6. **Change** (lines 2665 to 2689). Every change to plant, process, procedure or software goes through a
   procedure, temporary and urgent changes and "control of overrides/inhibits" included; each site needs
   guidance on "the difference between like-for-like replacement and a change".
7. **The regulator's own page on hand-over** (`hse-shift-handover-page/text.squeezed.txt`, lines 45 to 83; read
   whole, 140 lines of which the rest is site navigation). Hand-over has three elements: "a period of
   preparation by out-going personnel"; the exchange itself; "cross-checking of information by in-coming
   personnel as they assume responsibility for the task". It should be face to face, "two-way, with both
   participants taking joint responsibility", spoken and written, "based on an analysis of the information
   needs of incoming staff". "Many accidents have occurred because of failure of communication at shift
   handover, the majority of these involved planned maintenance work"; so "plan for maintenance work to be
   completed within one shift if possible". On central control rooms: "communications often suffer and
   operators can lose their previous (hands-on) overview of the real plant" (line 83).
8. **Sizes.** None beyond the periods above; no error rate of hand-over is given in either text.
9. **Place.** `pslg-fuel-storage-lopa/text.squeezed.txt`, lines 1140 to 1410 and 1997 to 2142; the page as
   given in item 7.

## K14. The reactor course, the rest of it: residence time, mixing faults read from a tracer, several steady states, washout, and where transport sets the rate (C1, C13; entry of the second reading successor)

Source: MIT OpenCourseWare 10.37, Chemical and Biological Reaction Engineering, spring 2007 (Green, Wittrup),
lecture notes 1 to 5, 7, 8, 10 to 22 and 25 (`c1-mit-10-37-reaction-engineering`), lines of
`text.squeezed.txt`. Lectures 6 and 9 are K3. Level: course notes, upper undergraduate. The equations came
through the text layer damaged; each law below was rejoined by reading and is given in words or in plain form.
Reaction examples in the notes are not recorded.

1. **The stirred tank at steady state** (lines 554 to 600). Volume needed = feed rate x conversion / rate, the
   rate taken at the exit state, because a well-mixed tank is everywhere at its exit state. The Damköhler
   number Da = (reaction rate at feed conditions x volume) / feed rate; for a first-order reaction Da = k x
   residence time and conversion X = Da / (1 + Da). Residence time is "average time a volume element of fluid
   stays in the reactor"; 1/k is the "average time until reaction for a given molecule". Small Da: the
   "molecule probably leaves before it can react".
2. **Time to reach steady state** (lines 620 to 661). After a start, the tank approaches its steady state
   exponentially with characteristic time (residence time) / (1 + Da); half way at ln 2 times that.
3. **Tanks in series approach the tube** (lines 662 to 679, 1005 to 1037). n equal tanks: outlet = inlet /
   (1 + Da)^n. One volume cut into n tanks: outlet = inlet / (1 + kV/(n v))^n. Sizes for kV/v = 3: one tank
   0.75 conversion, ten 0.93, a hundred 0.948, the tube (and the batch) 0.95. Reason given: the concentration
   "in 1st one is higher than would be in one large CSTR". A tube "behaves like an infinite number of
   infinitely small CSTRs".
4. **Batch against continuous** (lines 839 to 858, 901 to 927, 987 to 1004). Batch is marked better for small
   quantities, flexibility, expensive reactants, material that does not flow, and reactor size for a given
   conversion ("concentration stays higher longer"); the continuous tank for no shut-down and cleaning and for
   operability and control ("Manipulate only one setpoint, steady state"). A batch cycle is charge, reaction,
   discharge, clean; production rate = X C V / (t + t_down). The reaction time that maximises it satisfies
   (t + t_down) dX/dt = X; "There may be no optimum." At 90 % conversion of a second-order reaction a batch
   with long reaction time needs a volume of 2 x 0.9/(0.1) in the units where the tank needs 0.9/(0.1)^2
   (lines 987 to 1004: 18 against 90, the tank five times the batch, with down time taken equal to reaction
   time; the numbers are rejoined from a damaged line by this session's reading of the two formulas).
5. **Feeding slowly** (lines 933 to 952). A reactant is fed over time instead of charged at once: to remove a
   poisoning product, when a reactant slows the rate, for selectivity (start with B, feed A slowly, when A + A
   gives the by-product), to shift an equilibrium, to control the release of heat; in cell culture the carbon
   source is fed slowly and oxygen "must" be fed because it is sparingly soluble.
6. **Mixing faults diagnosed by a tracer** (lines 1293 to 1501). The residence time distribution E(t) is the
   probability density of the exit time of a fluid element; it is measured by a pulse (or step) of an inert
   tracer and the outlet curve normalised by its area. Ideal tube: a spike at the residence time. Ideal tank:
   an exponential, e^(-t/tau)/tau. Faults and their signatures: bypassing (an early spike added to the
   exponential); dead volume (the measured mean time is shorter than volume/flow); channelling in a packed bed
   (a peak for each channel beside the main one); axial dispersion (a broadened pulse). Tanks-in-series
   model: the number of tanks n = (mean)^2 / variance, both measured. Limit stated: the distribution is "useful
   for diagnosis, but not for reactor design. To calculate conversion, the most straightforward tactic is to
   model the non-ideal system as compartmental combinations of ideal reactors" (recirculation: a tube followed
   by a tank with recycle; dead volume: two tanks exchanging; bypass: a tank with a tube beside it).
7. **Several steady states, and which are stable** (lines 1604 to 1649, 1662 to 1722). In a tank with heat
   release, heat removal R(T) rises as a straight line with temperature; heat generation G(T) rises steeply and
   then flattens ("constant at high T": all is converted). They can cross at three points: "Three steady-state
   solutions"; "With multiple steady states must consider stability." Test: write the balances as dz/dt = F(z),
   expand about the steady state, d(dz)/dt = J dz with J the Jacobian; "if eigenvalues ... <0 then stable":
   a perturbation is "self correcting", else the state runs "off elsewhere". Isothermal operation by a large
   cooling bath, or by running at whatever temperature is found after building, is "not a good strategy, for
   design we want to know ahead of time"; real reactors "actually have hot spots" (lines 1540 to 1547).
8. **A growing population in a flow-through tank** (lines 1794 to 1888). At steady state the specific growth
   rate equals the dilution rate (flow/volume): the biological rate is set by a mechanical setting. With
   saturating growth kinetics the residual substrate is Ks D / (mu_max - D) and the biomass Y (S0 - that).
   Above D_max = mu_max S0 / (Ks + S0) there is no steady state: "washout", "the cells cannot grow fast
   enough". Productivity (biomass x D) peaks at D_opt = mu_max (1 - sqrt(Ks / (Ks + S0))), which for Ks much
   smaller than S0 is close to D_max: "Close to washout conditions. Operability would be difficult. We would
   not want to run too close". Biomass against D "is flat, then drops off sharply". Sizes: yield about 0.6 g
   biomass per g glucose, about 1.9 per g oxygen (lines 391 to 395). "Not easy to run at steady-state."
   Fed batch for very high densities ("hundreds of grams ... /liter"): the feed rate rises exponentially to
   hold the growth rate constant; feeding all at once would kill the cells (lines 1889 to 1920).
9. **Levels set by synthesis and removal; delay** (lines 2093 to 2182). For one messenger: level at steady
   state = synthesis rate / (degradation constant + growth rate); the approach to it has time constant
   1/(degradation + growth), "independent of the transcription rate constant". Protein likewise, on top of the
   messenger. Sizes: messenger half-life in the bacterium about 7 minutes on average; most proteins hours to
   days; delays of synthesis for a typical gene and protein tens of seconds (table at lines 2168 to 2171, its
   columns mixed). "the delay can dramatically destabilize feedback loops."
10. **Saturation and the slow step** (lines 253 to 332, 2251 to 2282, 2425 to 2533). An enzyme's rate is first
    order at low substrate and flat at high: rate = Vmax S / (Km + S), "The rate flattens out because all of the
    enzyme is bound"; the same form returns for a solid catalyst, rate = k [catalyst][A] / (1 + K_A[A] +
    K_B[B] + ...), the denominator counting "All the things that the catalyst binds to". "Rate limiting step
    determines the kinetics"; only one effective constant matters. Logic for a surface reaction: list the
    steps (adsorption, surface reaction, desorption), hypothesise the slow one, derive the law, check against
    rate data; the three hypotheses give three shapes of initial rate against pressure (straight line; rising
    to a plateau; flat).
11. **Binding times** (lines 1972 to 2030). Association about 10^5 per molar per second for protein pairs;
    half-time of a complex = ln 2 / k_off: millimolar and micromolar affinities last milliseconds to seconds,
    nanomolar minutes to hours, picomolar hours to weeks. Half-time to reach equilibrium = ln 2 / (k_on x
    ligand + k_off).
12. **Where transport, not chemistry, sets the rate.**
    - At a surface (lines 2364 to 2394): slow chemistry, the surface sees the bulk concentration and the rate
      is the chemical one; fast chemistry, the surface concentration is near zero and the rate is the transfer
      rate, coefficient x bulk concentration. Correlation for a sphere: Sh = 2 + 0.6 Re^(1/2) Sc^(1/3).
    - Gas into liquid (lines 2544 to 2602): oxygen saturates at about 1 mM and growth needs above about
      0.01 mM; the liquid film is the slow step; k_l a = 0.002 (power/volume)^0.7 (gas velocity)^0.2; growth
      cannot exceed k_l a x saturation x yield.
    - Inside a porous particle or a clump of cells (lines 2663 to 2767, 3035 to 3042): Thiele modulus squared
      = (characteristic diffusion time R^2/D) / (characteristic reaction time); small: reaction-limited, the
      substrate is "throughout"; large: diffusion-limited, it "can't make it to the center". Effectiveness
      factor = overall rate / rate if the surface concentration held everywhere = (3/phi^2)(phi coth phi - 1);
      plots of it against the modulus "all look the same" for many kinetics and shapes. In tissue, oxygen
      reaches about 50 to 100 micrometres (lines 2647 to 2651).
    - Tests from observed rates (lines 2904 to 2917): no external limit if (observed rate x bed density x
      particle radius x order) / (transfer coefficient x bulk concentration) < 0.15; no internal limit if
      (observed rate x particle density x R^2) / (effective diffusivity x surface concentration) is much below 1.
13. **What it cannot do.** Notes of lectures: laws and sketches, few sizes, no plant data. The stability test
    is local (small perturbations about a steady state). The growth law is "purely empirical (no mechanistic
    meaning)" and "Even the fit is not that good" (lines 342 to 346).
14. **Place.** `c1-mit-10-37-reaction-engineering/text.squeezed.txt`, lines 1 to 687, 834 to 1130, 1293 to
    3062 (lectures 23 and 24 are not in the file).

## K15. Feedback, feed-forward and cascade, the remainders of the three control texts: what each cannot see, the order of bringing a cascade up, and what happens when the master fails (C14; entry of the second reading successor)

Source: three pages of the University of Michigan open text on chemical process dynamics and controls
(Woolf and others; LibreTexts copies), sections 11.1 feedback, 11.2 feed-forward, 11.3 cascade, in the earlier
round's folder `research-runs\kit-arch-2026-12-01\F\woolf-control\` (`11-01.txt`, `11-02.txt`, `11-03.txt`;
lines of those files as they are, not squeezed). Level: undergraduate course text written by students. Read
here: 11-01 lines 38 to 121, 11-02 lines 64 to 138, 11-03 lines 41 to 208 (the parts after the first 8,500
characters, which the earlier round had read). Figures and the equations of 11-03 did not come through.

1. **Feedback: what it gives and what it cannot** (11-01, lines 59 to 62). It measures at the output, so it
   corrects "regardless of what caused the disturbance", needs no model of the process, can stabilise an
   unstable process and "can be easily duplicated from one system to another". Its cost is the lag: "a process
   deviation occurring near the beginning of the process will not be recognized until the process output";
   "Because the control responds to the perturbation after its occurrence, perfect control of the system is
   theoretically impossible"; it takes no action ahead of known disturbances; it "Can cause instability if
   incorrectly tuned" (line 85). Negative feedback converges toward the set point; positive feedback runs away
   "toward infinity ... or ... toward zero, which leads to a total blocking" (lines 39 to 47).
2. **Open loop** (11-01, lines 67 to 70; 11-02, lines 75 to 79). A controller that computes its action from a
   model and the current measurement without comparing the result to a set point: "the quality of the control
   system depends entirely upon the accuracy of the implemented model"; it operates "on 'faith'".
3. **Feed-forward** (11-02, lines 65 to 132). It measures the disturbance on the way in and computes the
   compensating action from a steady-state balance, so it "Does not require disturbance to propagate through
   system for detection". Limits, as the table states them: it "Cannot compensate for any disturbances that
   occur WITHIN the system"; "Requires infinitely accurate models"; "Requires infinitely accurate
   measurements". Two repairs: a correction constant found by trial against manual operation (which may turn
   out to vary with inlet conditions), and dynamic compensation for the different times the disturbance and the
   correction take to arrive (lines 66 to 74). "in practice feed-forward control is combined with feedback":
   feed-forward takes the measured inlet disturbances, feedback takes the rest and the model's error (lines 82,
   126). A benefit of running both: "the system is still somewhat able to adjust a variable if one mechanism
   fails since the two loops use different sensors" (line 84).
   Design in eight steps (lines 107 to 116, after Corripio): the objective and set point; the measurable
   disturbances and how fast each varies; the manipulated variable; the steady-state compensator; the
   disturbances re-ranked by their effect, their frequency and size, and the cost of the sensor; the feedback
   trim; whether dynamic compensation is needed; the diagram.
4. **Cascade** (11-03, lines 41 to 80). Two loops: the outer (primary, master) controls the variable that
   matters and its output is the set point of the inner (secondary, slave), which controls a faster variable
   nearer the actuator. It is useful when an error reaches the primary variable only after long dead time and
   lag, and when disturbances enter in several streams. Conditions (lines 74 to 80): a clear relation between
   the two measured variables; the secondary has influence over the primary; "Response period of the primary
   loop has to be at least 4 times larger than the response period of the secondary loop"; the major
   disturbance acts in the primary loop; the primary can carry a large gain. "If set up in reverse order, there
   will be a large propagation of error." Several inner loops are possible; tuning then is harder and "the
   inner most loop should be tuned first" (line 52).
5. **Bringing a cascade up** (11-03, lines 90 to 101). The inner loop first: put the primary in manual (this
   "will break the cascade and isolate the secondary"); tune the secondary as if alone; return it to its remote
   set point and put the primary in automatic; tune the primary; if the system oscillates, reduce the primary's
   gain. The secondary "must be tuned tightly (no oscillations when disturbance is added), otherwise the
   primary controller will be responding to oscillations due to the secondary controller as well as from
   disturbances".
6. **Failure** (11-03, lines 120 to 123). "A cascade system is not to be confused with a fail-safe system. The
   sole purpose of implementing a cascade control system is to make the system more responsive, not more
   robust. In a cascade system, if the master controller fails, the entire system will fail too." Redundancy
   must be built in (several master controllers and a selector); without it, the master is run by hand, or "an
   average of previous readings" is sent as a constant signal while it is repaired.
7. **Saturation** (11-03, lines 139 to 141). When the valve is fully open and the temperature is still low, the
   controller "surpasses the saturation limit of the actuator": it asks for more than the supply can give, and
   the integral part winds up, "preventing the system from responding". The repair in the example is a further
   loop that lets the demand reach the supply's own input.
8. **Sizes.** The factor of 4 between loop periods; in the worked comparison a tank whose own thermometer lags
   overshoots more under plain feedback than under cascade (lines 144 to 148; no figures in the text). Cost:
   cascade is not cheap ("Increased amounts of equipment and instrumentation", line 192).
9. **What it cannot do.** A student-written text: rules and examples, no derivations that survived the text
   layer, no plant data. K11 and K12 hold the graduate treatment.
10. **Place.** As given at each item.

## K1, added: the order of design as layers, and targets set before design (C8, C2; entry of the second reading successor)

Source: NPTEL course on process integration, module 1, lecture 2 (`c8-nptel-103107094-lecture2`), lines of
`text.squeezed.txt`. Read whole (lines 1 to 854); lines 384 to 854 are lists of institutes, firms and 125
references. Level: course lecture, introductory; it names methods and gives no derivation. K1 has the method.

1. **The onion** (lines 243 to 258). Design proceeds from the inside outward: the reactors at the core; "Once
   feeds, products, recycle concentrations and flow rates are known, the separators (the second layer ...) can
   be designed"; from the heat those two need, the heat exchange network (third layer); what heating and
   cooling remains goes to the utility system (fourth layer), which may belong to a whole site. The analysis
   "starts with the heat and material balance"; it can point back at "appropriate changes in the core process
   conditions" (layers one and two); and "targets for energy saving can be set prior to the design of the
   heat exchanger network". The method's "key strategy is to set targets prior to design" (lines 321 to 323).
2. **Why insight first, optimisation second** (lines 107 to 114). "The large number of structural alternatives
   in Process Design ... is significantly reduced by the use of insight, heuristics and thermodynamics, and it
   then becomes feasible to address the remaining problem and its multiple economic trade-offs with
   optimization techniques." The engineer sees "the big picture first, and the details later" (lines 18 to 19).
3. **Generations of process design** (lines 85 to 105). Laboratory invention and pilot plants; unit operations
   as building blocks; integration between units (heat recovery between streams); and a present trend to let
   "more than one phenomena (reaction, heat transfer, mass transfer, etc.) ... take place within the same piece
   of equipment", with savings in investment and operating cost, "based on trial and error" so far. Example
   (lines 31 to 36): a dividing-wall column joins two columns into one and removes a condenser and a reboiler.
4. **The same targeting carried to other resources** (lines 329 to 370). One algorithm is reported to set
   minimum-resource targets for heat, mass, water, hydrogen and carbon-emission networks; the table gives the
   correspondences: a level or quality (temperature; composition; contaminant concentration; purity), a flow, a
   load, a high-quality resource (hot utility; fresh water; make-up hydrogen) and a low-quality one (cold
   utility; waste water; purge).
5. **Sizes as reported** (lines 206 to 235). Fuel savings "of upto 25%" reported by named oil and chemical
   companies; across industries energy savings of 10 to 35 %, water 25 to 40 %, hydrogen up to 20 %. The
   conditions of these figures are not given in the lecture.
6. **What it cannot do.** The lecture does not show how a target is computed (K1 does) and gives no case.
7. **Place.** `c8-nptel-103107094-lecture2/text.squeezed.txt`, lines 1 to 383.

## K5, added: what may be claimed for each kind of layer, and what makes two layers one (C10; entry of the second reading successor)

Source: UK regulator's technical measures document "Control systems" for major-hazard sites
(`hse-comah-control-systems`), lines of `text.squeezed.txt`. Read: lines 40 to 879 (the document; before and
after it is site navigation). Level: regulator's guidance for assessors. K5 has the law, K13 a worked case.

1. **Ceilings on what may be claimed** (lines 139 to 189, 286 to 289, 758 to 787).

   | layer | best that may be claimed |
   |---|---|
   | the ordinary process control system | a dangerous failure rate "not ... less than 10-5" per hour (or 1 in 10 on demand); in a risk evaluation its failure counts "as part of the hazard initiation sequence rather than a risk reduction measure" |
   | an operator acting on demand | 1 in 10 "typical"; "not better than" 1 in 100 "Where exceptional care has been taken in design of human factors such as alarm management, instructions and training, and where such arrangements are monitored and reviewed" |
   | a high-integrity instrumented protective system | not better than 10-9 dangerous failures per hour in continuous or high-demand use; 10-6 on demand in low-demand use (the top level of the standard) |

   Low demand is "not more than once/year". An alarm for which better than 1 in 10 is claimed becomes, with its
   operator, a safety system that needs its own integrity level (lines 322 to 325).
2. **Two measures against two kinds of failure** (lines 222 to 232, 483 to 497). Random hardware failure is
   met by reliable parts, fault tolerance by redundancy ("2 out of 3 voting for sensors") and fault detection
   (diagnostics, proof tests). Systematic and common-mode failure is met by a managed life cycle, independence
   "from common utilities, common management systems and other protective systems", and diversity. The two do
   not substitute: "Diversity of elements is not effective for protection against random hardware faults, but
   is useful in defence against common mode failures". And "redundant (non-diverse), cross monitored control
   processors are extremely vulnerable to common mode failure" (lines 775 to 776).
3. **What independence has to cover** (lines 431 to 466). Shared components, shared indication, shared power,
   shared rooms and cable routes, shared maintenance procedures and people: for each interface "the method of
   achieving independence should be defined". Where two instrumented systems together give the risk reduction,
   they differ in "technology, construction, manufacturer or software". A protection that must act (inject,
   cool) and not merely stop depends on its utilities, which then belong to it and need its integrity.
4. **The ordinary system must not load the protection** (lines 158 to 165, 742 to 757). A control system that is
   not safety-related still matters "Where [its] failure can raise the demand rate on the safety related
   system"; it is designed so that its failure "does not place a rate demand in the protective system which was
   not anticipated", and "to prevent or verify operator commands which might place a demand upon the protective
   system". It must not carry a safety function inside a sequence it runs (lines 777 to 783).
5. **Integrity lives in detection and repair** (lines 299 to 307, 666 to 685, 705 to 709). "the integrity of a
   safety related system is critically dependant upon the detection and correction of dangerous failures."
   With little self-diagnosis it depends on the proof-test interval; rule of thumb for low demand: the interval
   "an order of magnitude less than the mean time between failure of the system and the demand rate". With much
   self-diagnosis it depends on how often the diagnostic runs and on the mean time to repair, which is
   monitored against the design figure. Tests are end to end and "at the conditions which would be expected at
   trip". After a test, how the sensor is reinstated and how that is verified is written down (lines 528 to 529).
6. **Measure the thing itself** (lines 498 to 524, 802 to 806). "Use of measurement which is as direct as
   possible"; an analogue transmitter rather than a switch (a stuck one shows); the protection's reading
   compared with the control system's reading of the same variable. Diagnostics "designed to reveal the failure
   as directly as possible": the stirrer's torque rather than its shaft speed, "which will not reveal blade
   loss"; coolant flow rather than "pump stopped". "Actuators are frequently the most unreliable part of the
   tripping process" (lines 572 to 573): fail to the safe state on loss of signal or power; exercise them in
   service (a partial stroke), which "is not proof testing" but adds diagnostic cover.
7. **Alarms within what a person can act on** (lines 315 to 418). "The presentation of alarms should not exceed
   that which the operator is capable of acting upon"; else they are ranked so that the most important are dealt
   with "without distraction of the others". Techniques named: grouping and first-up; eclipsing a lower alarm
   when the higher activates; suppressing alarms of plant that is out of service or of a mode that is not
   running; automatic load shedding; shelving, with controls that return a shelved alarm to service. "Matters
   which are not worthy of operator attention should not be alarmed"; logging is the alternative. A
   safety-related alarm has a written response that is "simple, obvious and invariant", stays in view while
   active, and is independent of the control system. Monitored: presentation rate, response times, standing
   alarms and their duration, repeats.
8. **Overrides, changes, remote access** (lines 686 to 740). Overrides are authorised, recorded, monitored and
   reviewed. A modification system prevents unauthorised changes and checks that authorised ones "are not ill
   conceived". Remote diagnosis can cause danger "by initiating unexpected operations ... or by diverting the
   control system processor from time critical functions"; its mode is restricted (monitoring only; operator
   functions; software change possible).
9. **Reactions that release heat** (lines 788 to 810). They "tend to be unstable" and need protection
   "continuously throughout the reaction stage", which rests on utilities; "loss of any single utility may be a
   dangerous failure". The protection is sized for "the most extreme" case.
10. **What it cannot do.** Guidance without a worked calculation; the ceilings are stated, not derived. A
    learning or expert system in direct control "should be considered novel" (lines 811 to 815).
11. **Place.** `hse-comah-control-systems/text.squeezed.txt`, as given at each item.

## K16. Batch control by the industry standard: the recipe knows the process, the equipment knows itself, and every batch is one unrepeatable instance (C16; entry of the second reading successor)

Source: a vendor's overview of its batch control module, built on the batch standard ISA-88 of 1995
(`copadata-batch-control`), lines of `text.squeezed.txt`. Read whole (lines 1 to 703). Level: vendor paper;
a product description, so claims of advantage are the vendor's. All rights reserved by the vendor: the entry
paraphrases. Kept for what it says of the standard's structure; the product's own features are left out.

1. **Two kinds of control, kept apart** (lines 62 to 86, 176 to 182). Equipment control (in the unit's own
   controller) knows how to run its hardware: a loop with a sensor, a set point and an output. It does not know
   how loops join into a process. Process control (the recipe) has phases, each linked to one equipment loop,
   joined into a flow with a start order, logic and parameters. The consequence stated: each equipment loop is
   built for the equipment's design maximum; any process inside those limits is a recipe; a change of process
   needs no change of the equipment, and only the recipe is validated again.
2. **Hierarchy** (lines 84 to 86, 245 to 251, 311 to 328). A phase is the smallest element and the only one that
   touches equipment. Phases belong to a unit (usually one physical vessel). Phases are grouped into operations,
   which "act like small recipes within the recipe" and show a summary; a recipe holds operations and phases.
   Operations are introduced because a large process built of bare phases "become[s] very involved".
3. **Master recipe and control recipe** (lines 87 to 95, 368 to 371, 425 to 451). The master recipe holds the
   process knowledge: the flow, the decisions, the parameters. It is tested, then released. A control recipe is
   generated from a released master recipe only, for one batch, and can be executed once, so every batch is
   traceable to its own instance with its own record of execution. Parameters are scoped (lines 183 to 198):
   fixed at engineering (how a phase talks to its equipment); changeable in the master recipe (a set point that
   differs by product); changeable in the control recipe (a quantity known only when the batch is made). An
   identifier from outside (the job) ties the batch to the supply chain. A test mode runs an unreleased master
   recipe on live equipment, only when the recipe is complete and free of errors (lines 406 to 411).
4. **The state model keeps the two in step** (lines 96 to 120). Each phase has states (idle, running, pausing,
   paused, complete, and holding, aborting and the like). States ending in "-ing" are transient: the recipe
   engine asks, the equipment carries out its own logic for that change and then reports the settled state; the
   engine waits there until told to resume. Who decides that a phase is done can sit on either side: the
   equipment reports "done", or it reports the measured value and the engine compares it with the set point
   (lines 170 to 175).
5. **Flow elements the standard allows in a recipe** (lines 374 to 396). Start and end; phases; transitions
   (hold the flow until a condition is true); parallel branches (simultaneous independent sequences, on separate
   units or on one); decision branches; jumps forward or back; allocation and release of a unit; operations.
6. **Units are reserved** (lines 329 to 346). Several recipes run at once across a plant, and one vessel cannot
   serve two. By default a unit is held by a recipe while one of its phases is active and released when the
   phase ends; explicit allocation and release placed in the recipe hold a unit across phases. A phase can show
   "waiting for unit allocation" (line 127).
7. **Events and reactions** (lines 281 to 310). Phase events, warnings (a waiting period exceeded, a phase
   started more than once), state changes, mode changes (manual, semi-automatic, automatic), loss of
   communication and controller errors can each trigger a reaction: write a command, record an entry in the
   audit trail, change the recipe's state or mode.
8. **Manual steps inside the record** (lines 538 to 544). A phase can ask the operator to do a task and to
   enter a value, and wait for it; the entry is stored with the automatic data, which the paper says removes
   missing entries from a batch record.
9. **Sizes.** None: no batch counts, times or error rates.
10. **What it cannot do.** It is one vendor's reading of the standard, with no case and no measurement. The
    synchronisation between the two controls is "not fixed" in this product and is configured per phase (lines
    132 to 135); the paper gives no account of what goes wrong when the two disagree.
11. **Place.** `copadata-batch-control/text.squeezed.txt`, as given at each item.

## On disk and not read by this session (chemistry)

(Read since by the reading successor and written up above as K11, K12 and "K2, added": the control procedure for
complete plants, the three course parts, the blocked-channel paper. The rest of the table below still stands.)

(Read since by the second reading successor, 8 December, and written up above as K13, "K7, added", K14, K15,
"K1, added", "K5, added" and K16: the task-group report, the rest of the reaction-engineering course, the
remainders of the three control texts, the process-integration lecture, the regulator's two pages, the vendor
paper. **Of the table below only two rows still stand: the scanned chapter and the founder's lecture, both of
which need rendering as pictures.**)

| inventory id | folder | what it is |
|---|---|---|
| C3 | `c3-skogestad-cce2004-complete-plants` | the author's paper on control structure design for complete plants (the procedure in full) |
| C3 | `c3-thailand19-course1`, `-course5`, `-course7-kaistha` | three parts of the 2019 short course on economic process control |
| C3 | `c3-skogestad-2004-chapter` | a scanned book chapter; no text layer; needs rendering as pictures |
| C6 | `merrifield-nobel` | the founder's lecture on building a chain on a solid support; the text layer splits every word; needs rendering as pictures |
| C7 | `mdpi-parallel-flow-distribution` | detection of a blocked channel in parallel reactors |
| C8 | `c8-nptel-103107094-lecture2` | process integration lecture with the onion diagram |
| C10 | `pslg-fuel-storage-lopa`, `hse-comah-control-systems` | worked guidance on layers of protection; a regulator's page on control systems |
| C16 | `hse-shift-handover-page`, `copadata-batch-control` | the regulator's shift hand-over page; a vendor paper on batch control |
| C1 | `c1-mit-10-37-reaction-engineering` | the other 22 lectures of the course |
| C14 | earlier round's folder `kit-arch-2026-12-01\F\woolf-control` | the remainders of the three control texts |

Still lost after this session (chemistry): C2 (the book), C4 in part (hold points), C5 as a taught method (the
chapter behind a subscription), C9 as a course text, C12, C13, C15 (pictures), and the sizes owed for F1 to F16
except where an entry above gives them.

## The sizes owed (inventory section 4): which rows the entries serve (third reader, 8 December 2026)

The inventory's table (`LOST-INVENTORY.md`, section 4) was opened and set against every entry above. The table is
left as it is; this is the marking. "Served" means the entry gives figures of the kind the row asks for, under
stated conditions; "partly" names what is still missing. The E-rows (genetics) are not marked here: genetics is
held for another reader.

| row | owed | served by | still owed |
|---|---|---|---|
| F1 to F4 planning backwards | yield arithmetic, linear against convergent; size of the plan tree and how the strategies cut it | partly, by the planners in `FIELD-PUBLISHED-SYSTEMS.md`: B3 item 6 (a search limited to 5,000 nodes against a catalogue of a few hundred thousand; first-choice accuracy of one-step proposers 33 to 53 %), B1, B2 | the yield arithmetic with per-step figures; no K entry gives it |
| F5, F6 protection and work-up | share of steps and of material lost to them | none | all |
| F7 on a support, excess and one wash | stepwise yield per cycle, the length it allows, what capping does | none (the source is `merrifield-nobel`, which still needs rendering) | all |
| F8 one operation over many substrates | library sizes, identity by tag, error rates | none in chemistry; the computational screen C3 gives library sizes of another kind (a billion molecules docked, not made) | all for made libraries |
| F9, F15 the slowest stage; batch cycle time | worked sizes | partly: K4 item 6 (four trains; limiting units in the high 90s of utilisation on two); K16 gives the state model but no times | worked cycle times |
| F10 design by levels | how many alternatives are cut at each level | none directly; "K1, added" gives the order of levels without counts; K11 item 13 counts regions of operation (at most 2 to the n of the constraints: 32, then 16, 15, "in practice 8"), which is a count for operation, not design | the counts per design level |
| F11, F12 reactor, separator, recycle, purge | the loop's law in full (recycle ratio against conversion per pass and purge fraction) | partly: K3 (the target is the production rate, not conversion per pass, line 123); K14 items 1 to 3 (volume = feed rate x conversion / rate; tanks in series approach the tube); K11 "Recycle" (snowballing, "no feasible steady states" beyond a point, balances close slowly) | the recycle-ratio law with purge, in numbers |
| F13, F14 the loop near capacity; layered control | the snowball's gain as a formula; time-scale separation between layers | partly: K11 (layers "separated by time scale": weeks, days and shorter; snowballing in words); K15 item 8 (a factor of 4 between the periods of inner and outer loop); K12 (switching order when a limit becomes active) | the snowball gain as a formula |
| F16 order of separations | count of possible sequences against the number of products | none | all |

Entries whose sizes serve no row of the table, because the earlier notes held no such mechanism: K13 and "K5,
added" (layers of protection: integrity levels, the worked frequency sum, human reliability figures, margins sized
from response time), "K7, added" (no sizes), K14 items 4 to 12 (washout, several steady states, transport-limited
rates, binding times), "K2, added" (flow spread under 2 % and under 5 % across five reactors; a blocked one at
10,000 times the resistance). They are sizes for mechanisms the inventory's rows did not list.
