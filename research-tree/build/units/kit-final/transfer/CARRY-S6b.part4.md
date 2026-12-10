
## Group 3. Accuracy from independent looks

### S6b-28. The law of the layers: a sum over causes, each cause multiplied only by the layers that are independent of it
- From: FIELD-CHEMISTRY: A2-033, A2-036, A2-039, A2-040 (K5 items 1, 2, 4 and 5; pfd lines 29 to 31, 127 to 146),
  A3-007, A3-008, A3-009, A3-010, A3-011, A3-012, A3-013, A3-014, A3-021 (K13 items 1 to 3 and 6; report lines 778 to
  801, 3137 to 3420, 3422 to 3521, 3792 to 3819); ACC-O6: O6-28, O6-29 (pfd lines 269 to 337, 338 to 522).
- In the field: the method: the risk from the process with its ordinary control; the tolerable risk; their ratio
  is the reduction needed; the reduction of the other layers is taken out; what remains is asked of the
  instrumented function (pfd 131 to 138). Law: "Likelihood = CM1xCM2xCM3xCM4x{(IE1xIPL1xIPL2)+(IE2xIPL1xIPL2)+
  (IE3xIPL2)}" (report 3387): the third cause is the failure of the gauge itself, so the layer built on that
  gauge is left out of its term. A layer is "a device, system or action that is capable of preventing a scenario
  from proceeding to its undesired consequence, independent of the initiating event or the action of any other
  layer ... The effectiveness and independence of an IPL must be auditable" (3494 to 3497). The requirement on a
  further layer: "(Intermediate Event Likelihood)/(Mitigated Event Likelihood) gives the required RRF", after all
  causes are summed, "So far no credit" being taken for it (pfd 327 to 334). Sizes, the worked tank: causes 52
  x 0.01 x 0.1 = 0.052 a year (a wrong calculation missed by cross-checks), (52 x 2) x 0.001 x 0.5 x 0.1 = 0.0052
  (a wrong line-up), 0.0006 (the gauge, from a failure-modes study) (report 3254 to 3310); layer 1, the gauge's
  alarm and the operator, 0.1, a second alarm on the same gauge adding nothing since "there is a common mode of
  failure for them" (3320 to 3331); layer 2, an independent switch tested every six months at 0.007 with an
  operator at 0.01, "((1-0.007)*0.01)+0.007 = 0.017" (3333 to 3347); modifiers 0.4, 0.3, 0.05, 0.8 (3355 to
  3381); result "5.1 E-07 or 1 in 2 million years" (3389) against a criterion of 1 in a million. A second case
  with an automatic valve gives "2.3 E-07" (3816); its table's columns are shifted, and the result is reproduced
  with 0.005 for layer 2 on all three causes and 0.6 for the first modifier [mine, as the old account found]. The
  method "uses order of magnitude assumptions" (3425 to 3427); near the criterion "a more rigorous assessment may
  be required" (3382 to 3385); the example "does not present a model solution" (797 to 798). The criterion is
  for one person's risk from a whole undertaking: "a risk from a single accident scenario ... would only be
  broadly acceptable if it were the only possible cause" (3463 to 3473). Credits: an alarm "up to a RRF of 10" if
  it is "independent of the BPCS", there is "sufficient time for an operator to respond, and an effective action
  to take"; a layer counts from a factor of 10; relief devices "usually qualify for" 100 (pfd 317 to 326). The
  model is one-dimensional: a layer only lowers how often, not how much (128 to 129); what is tolerable is not
  settled by the method (140 to 145); demand rates are hard to know "unless excellent records of all incidents
  are available" (145 to 146). Two further worked analyses (a compressor; a pipeline with three outcomes, required
  factors of 385, 16 and 20) are in ACC-O6; the compressor's text and table differ as printed.
- In the kit: the record computes the looks a place needs from one fault share e0 and one miss share m per look
  (`TRANSFER.md` group 3, points 1 and 2). A rule the kit could follow, from the field's law: faults are split by
  kind of cause, and a look is counted against a kind only if it is independent of that kind's cause.
- Law carried: faults per landed place = sum over kinds k of [share of raw attempts with a fault of kind k x the
  product, over the looks independent of k's cause, of the share of kind k each misses]. The requirement on a
  look still to be added = that sum / the share the job allows per place (eps/N). A test the writer wrote under
  a wrong reading of the request is built on the failed gauge: it is left out of that kind's term. For
  illustration [mine]: kinds per attempt 0.10 (a wrong reading), 0.08 (a slip), 0.02 (wrong at a border); the
  writer's own test misses 0.1 of slips and all of the other two; an independent look misses 0.3 of each; the
  whole check misses 0.2 of border faults and 0.5 of the rest. Sum = 0.10 x 0.3 x 0.5 + 0.08 x 0.1 x 0.3 x 0.5 +
  0.02 x 0.3 x 0.2 = 0.015 + 0.0012 + 0.0012 = 0.0174. For 100 places and 5 % of jobs allowed back with a fault the
  place's share is 0.0005: a further factor of 35 is needed, and 86 % of the sum is the kind with the
  fewest independent looks. The modifiers have a counterpart: what stands between a landed fault and harm (found
  by the owner before use; undone at no cost).
- Condition carried: independence that can be audited (S6b-31). Shares per kind: not measured (Q8, Q10, split by
  kind). The field's own caution carries: orders of magnitude, not figures.
- Size carried: the field's 5.1 in 10 million. For the kit nothing before Q8 and Q10 by kind.
- Group: 3 (points 1 to 3).
- Competes with, depends on: sharpens the record's count n = ln(e/e0)/ln(m), which treats all faults as one
  kind and every look as independent of every cause; depends on S6b-29, S6b-30, S6b-31.
- Opened: pfd 80 to 146, 254 to 337, 355 to 372; report 778 to 801, 3113 to 3125, 3252 to 3389, 3422 to 3430, 3461 to
  3481, 3493 to 3556, 3792 to 3819.

### S6b-29. A layer is worth what its testing makes it: failure on demand from failure rate and test interval; one function, two worths
- From: FIELD-CHEMISTRY: A2-034, A2-035, A2-037, A2-038 (K5 items 2 and 3; pfd lines 83 to 125, 152 to 170), A3-020
  (K13 item 6; report lines 457 to 461, 826 to 837, 1125 to 1139), A3-076, A3-080 (K5 added, items 1 and 5; comah
  lines 139 to 157, 286 to 307, 666 to 685, 705 to 709); ACC-O6: O6-22 (pfd lines 164 to 174).
- In the field: for a function called on rarely the accident rate is the demand frequency times the probability
  it fails on demand; for one in frequent or continuous use it is its failure rate (pfd 85 to 92). "PFD =
  lambda T/2", T the proof-test interval, "provided the function can be proof-tested at a frequency that is
  greater than the demand rate"; "the test frequency, 1/T, should be at least 2 and preferably [at least] 5 times
  the demand frequency" (93 to 100). The two modes divide "at one demand per year", with test intervals of 3 to 6
  months "the shortest feasible" (106 to 109). Worked: a function with a mean time to failure of 50 years guards
  a hazard every two weeks, level 1; "The high demands effectively proof-test the function against the low
  demand rate hazard", once in ten years: "PFD = 0.04/(2 x 50) = 4 x 10^-4; SIL3"; "So what is the SIL achieved by
  the function? Clearly it is not unique" (110 to 119). Levels on demand: 1, between 1 in 10 and 1 in 100; 2, to
  1 in 1,000; 3, to 1 in 10,000; 4, to 1 in 100,000 (154 to 159, the signs of the exponents lost and read from
  the column of factors); in continuous use, per hour, level 1 10^-6 to 10^-5 down to level 4 10^-9 to 10^-8 (166
  to 171, read the same way). Ceilings: 10^-6 on demand and 10^-9 an hour (comah 286 to 289). Dead unseen:
  two-state detectors "may be inactive for long periods and may develop unrevealed faults. Such faults cause the
  system to fail to danger when required" (report 826 to 829); in the incident behind the report the gauge
  showed a level that "remained static" while about 550 cubic metres an hour flowed in (459 to 461). Tests are
  "end to end", their period "determined by calculation" from the failure rate and the failure on demand needed
  (832 to 836). "the integrity of a safety related system is critically dependant upon the detection and
  correction of dangerous failures": with little self-diagnosis, on the proof-test interval; with much, on "the
  frequency of diagnostic checks, and the mean time to repair" (comah 299 to 307), the repair time watched
  against its design figure (705 to 709). Rule of thumb: the interval "an order of magnitude less than the mean
  time between failure of the system and the demand rate" (670 to 672). Tests "at the conditions which would be
  expected at trip" (679).
- In the kit: a check or a look is a function on demand, a demand being a fault of its kind arriving. It has a
  miss share while alive and a rate of going dead unseen (a test that no longer runs, a hook switched off, a
  check that passes everything after a change). A rule the kit could follow: each guard's worth is stated per
  kind of fault, and the planted-fault interval is computed from the rate of real faults of that kind.
- Law carried: miss share = miss share alive + (rate of going dead x interval between proofs)/2 [mine, the
  field's law with the alive part added]. Real catches are proofs: a guard that catches something every few
  minutes proves itself; against a rare kind its worth is only what those frequent catches prove, (rate of going
  dead x interval between catches)/2. The record's 2 to 5 times (group 3, point 6) is confirmed at the source.
  The field's worked case reads over unit for unit with "year" as "job": a guard that goes dead once in 50
  jobs and catches a real fault 25 times a job has 4 in 10,000 against a kind met once in ten jobs [mine].
- Condition carried: proofs more frequent than demands of the rare kind: a choice of the kit. Proofs end to end
  and at the conditions of a real demand (a planted fault of the real kind, through to the landing). The rate
  of going dead: not known.
- Size carried: the levels and the ceilings are the field's, for hardware. The kit's two rates per guard are
  to be counted.
- Group: 3 (point 6).
- Competes with, depends on: competes with treating a check that exists as a check that works; S6b-36 (the
  leading count: was the proof done) reports it.
- Opened: pfd 80 to 125, 150 to 214; report 457 to 461, 826 to 837, 1125 to 1139; comah 139 to 189, 286 to 325, 666 to
  709.

### S6b-30. What may be claimed for each kind of layer before it is measured, and what the claim depends on
- From: FIELD-CHEMISTRY: A3-015, A3-016, A3-017, A3-019 (K13 items 4 to 6; report lines 728 to 732, 757 to 760, 792 to
  801, 3522 to 3790), A3-074, A3-075 (K5 added, item 1; comah lines 139 to 189, 322 to 325, 758 to 787).
- In the field: the ordinary control system "may not be [claimed at] less than 10-5 dangerous failures/hour",
  and its failure, at that rate "or 10-1 failures on demand", is "considered as part of the hazard initiation
  sequence rather than a risk reduction measure" (comah 758 to 761, 784 to 787). An operator on demand: "a figure
  of 10-1 is assumed"; with "exceptional care ... in design of human factors such as alarm management,
  instructions and training, and where such arrangements are monitored and reviewed", "not better than 10-2"
  (172 to 178); an alarm claimed at better than 1 in 10 becomes with its operator a safety system that needs its
  own level (322 to 325). The report's collection: 0.1 "typical" with no basis given; "0.1 where there is a 10
  minute response time, and 0.01 for a 40-minute response time ... 'the longer the time available for action,
  the lower the PFD'"; 0.01 to 0.1 in two guides, "The minimum limit is stated as 0.01"; a routine task 1 in 100
  to 1 in 10,000; from the 1983 handbook, for response to an annunciated alarm, "1 in 10 000 for a single panel
  operator; 1 in 100 000 for two independent panel operators; 6 in 100 000 for two panel operators without
  complete independence" (report 3524 to 3554). "operators must be able to justify each and every claim" (792 to
  794); the claims rest on conditions kept "at all times" [account: Table 3]. "The probability of human error
  increases in proportion to the number of critical actions required" (758 to 759). A system under level 1 may
  still give "a risk reduction of up to a factor of 10" (729 to 730).
- In the kit, as limits on what may be claimed until measured: the writer is on the side of the cause: its own
  test of its own work is not counted as a layer (S6b-28); a look by a model, 1 in 10, and not better than 1 in
  100 where its design is watched and reviewed; a program's check, nothing missed of the kinds it tests and
  everything else (the record has these, `TRANSFER.md` lines 468 to 470). What the report adds, as rules the kit
  could follow: a look's claim is tied to the room it is given (one plain question with time against many at
  once); and every claim is listed with the conditions it rests on.
- Law carried: a second look without complete independence bought a factor of 1.7 (1 in 10,000 to 6 in
  100,000) where full independence bought 10 [mine, from the handbook's figures]: partial dependence removed
  most of the second look's worth. Faults per place rise in proportion to the critical decisions in it: e0 is
  about (decisions) x (fault share per decision), the record's "flat order" (group 7, point 2).
- Condition carried: every figure is for people and hardware. Whether a model's looks stand in the same ratios
  is Q9; nothing read measures it.
- Size carried: the ceilings as limits on claims; no fault rate of the kit.
- Group: 3 (points 2 and 3); touches 7, point 2.
- Competes with, depends on: competes with counting two looks by one model as two layers (`TRANSFER.md` section 5,
  row 10); depends on Q9.
- Opened: comah 139 to 189, 286 to 325, 742 to 787; report 728 to 735, 757 to 760, 778 to 801, 3493 to 3556.

### S6b-31. What makes two layers one: common cause; two kinds of failure with two remedies that do not stand in for each other
- From: FIELD-CHEMISTRY: A3-018 (K13 item 6; report lines 427 to 429, 3348 to 3352), A3-077, A3-078, A3-079, A3-084
  (K5 added, items 2 to 4 and 9; comah lines 158 to 165, 222 to 232, 431 to 497, 742 to 810).
- In the field: "The example does not provide diversity of response as both IPLs are dependent on operators ...
  there may be common-cause failure, such as a major distraction that affects the whole site" (report 3348 to
  3351); "extreme care should be taken when claiming high reliability and diversity, particularly for multiple
  human interventions" (427 to 429). Random hardware failure is met "by hardware reliability, fault tolerance
  (e.g. by redundancy) and fault detection"; systematic and common-mode failure "by a properly managed safety
  lifecycle, independence from common utilities, common management systems and other protective systems, and by
  diversity" (comah 224 to 229). "Diversity of elements is not effective for protection against random hardware
  faults, but is useful in defence against common mode failures" (491 to 493); "redundant (non-diverse), cross
  monitored control processors are extremely vulnerable to common mode failure" (775 to 776). Independence
  covers interfaces "(e.g. for indication, monitoring or shared components)", "shared utilities (e.g. power),
  environment (e.g. accommodation, wiring routes) or management systems (maintenance procedures, personnel)"; for
  each "the method of achieving independence should be defined" (434 to 438); two systems that together give the
  reduction differ in "technology, construction, manufacturer or software" (445 to 449). A protection that must
  act, not only stop, depends on utilities, and "The scope of the protective system therefore includes all
  utilities upon which it depends" (457 to 461); for reactions that release heat "loss of any single utility may
  be a dangerous failure" [account]. The ordinary system must not "place a rate demand in the protective system
  which was not anticipated in its design", is designed "to prevent or verify operator commands which might
  place a demand upon the protective system" (744 to 757), and does not carry a safety function inside a sequence
  it runs (777 to 783).
- In the kit: the record lists the shared things pair by pair (`TRANSFER.md` group 3, point 3). Rules that add
  to it: (i) a look's misses are sorted into chance misses of what it can see, and blind spots it shares with
  every copy of itself; repeating the same look (a vote of two in three) is for the first, another kind of look
  (another model, a program, another statement of the request) for the second, and neither does the other's
  work; (ii) the table of independence has the field's rows: what both are shown, what both read first (the
  prefix), who made both (the model), the reading of the request both were given, the tools and checks both
  call; (iii) a look that must mend, not only reject, depends on its own window and tools, which then count as
  part of it; (iv) the writer's side is kept from raising the demand on the looks beyond what they were sized
  for.
- Law carried: rule (iv) in numbers: at a fixed miss share, faults that pass rise in step with raw faults, so a
  change of writer that doubles e0 doubles what lands. No counterpart: a failure rate per hour.
- Condition carried: independence between looks by one model is not known (Q9).
- Size carried: none in these lines; S6b-30 has the one figure for partial dependence.
- Group: 3 (point 3).
- Competes with, depends on: competes with repeated looks by one model with cross-checking (the field's most
  exposed form); depends on Q9.
- Opened: report 427 to 429, 3252 to 3389; comah 139 to 189, 222 to 232, 431 to 466, 483 to 529, 742 to 787.

### S6b-32. Measure the thing itself, in a form that shows when it is stuck
- From: FIELD-CHEMISTRY: A3-081 (K5 added, item 6; comah lines 498 to 529, 572 to 573, 802 to 806).
- In the field: dangerous failures of sensing are lessened by "measurement which is as direct as possible"; by
  "analogue devices (transmitters) rather than digital (switches)"; by "comparison against the equivalent
  control system PV" (comah 505 to 524). "Diagnostics should be designed to reveal the failure as directly as
  possible": "Agitator torque rather than shaft speed (which will not reveal blade loss)"; "Cooling water flow
  rather than pump stopped" (802 to 806). "Actuators are frequently the most unreliable part of the tripping
  process" (572 to 573). After a proof test, how sensors "are reinstated and how such reinstatement is verified"
  is written down (528 to 529). Exercising a valve in service adds cover but "is not proof testing" [account].
  Sizes: none.
- In the kit, as rules it could follow: a check reads the behaviour of the changed code (a test that ran), not a
  stand-in for it (a worker's statement that it ran, a wrapper's exit code, a file's presence); it gives a graded
  reading (how many passed, which lines were reached) and not only yes or no, since a stuck yes looks like a
  yes; its reading is compared with the worker's own report of the same thing, a difference being a signal; the
  last element, the landing, is proved in service; after a planted fault the guard is put back and that is
  verified.
- Law carried: none numeric; a rule of form.
- Condition carried: a direct measurement exists only where the change has runnable behaviour (the record's
  limit: no check, no selection).
- Size carried: none.
- Group: 3 (touches new: enforcement outside the model).
- Competes with, depends on: competes with a check on the worker's own account of its work; S6b-29 (the proof)
  uses rule five.
- Opened: comah 483 to 529, 570 to 575, 802 to 806.

### S6b-33. Alarms kept within what can be acted on
- From: FIELD-CHEMISTRY: A3-082 (K5 added, item 7; comah lines 315 to 418; report lines 3337 to 3344).
- In the field: alarm systems "alert operators to plant conditions ... which require timely action or
  assessment" and "have a role in enabling operators to reduce the demand on the safety related systems" (comah
  316 to 321). "The presentation of alarms should not exceed that which the operator is capable of acting upon";
  else they are ranked; means: grouping and first-up, eclipsing a lower alarm by a higher, suppressing alarms of
  what is out of service, shedding, shelving with a return to service; "Matters which are not worthy of operator
  attention should not be alarmed", logging being the alternative; a safety-related alarm has a response that is
  "simple, obvious and invariant"; presentation rate, response times, standing alarms and repeats are watched
  [all account: lines 326 to 418 were not opened]. In the worked tank the alarm is shown "in a way that anyone in
  the control room can respond to it", the response is simple and "no diagnosis is required" (report 3338 to
  3342).
- In the kit: what a dispatcher raises to a model turn or to the owner. A rule it could follow: nothing is
  raised beyond what its receiver can act on in the time it has; everything else is logged; what is raised has
  one fixed response and no diagnosis left to do.
- Law carried: none numeric. The link to S6b-30 carries: an alarm for which better than 1 in 10 is claimed is
  itself a guard and is proved like one.
- Condition carried: a person's rate of acting has no stated figure in the lines opened. For a model turn the
  rate is not known.
- Size carried: none.
- Group: 5 (touches new: running unattended, and 3).
- Competes with, depends on: competes with reporting every event upward; S6b-36 (report by exception) is the
  same rule for counts.
- Opened: comah 286 to 325; report 3252 to 3389.

### S6b-34. Overrides and changes: every bypass authorised, recorded and returned; whatever is not like-for-like goes through a review before the next start
- From: FIELD-CHEMISTRY: A2-047 (K6 item 4; csb lines 62 to 71, 81 to 93, 144 to 148), A3-032 (K7 added, item 6;
  report lines 2665 to 2689), A3-083, A3-085 (K5 added, items 8 and 10; comah lines 686 to 740, 811 to 815).
- In the field: procedures cover "Override management (authorisation, security, recording, monitoring and
  review of overrides, reset requirements)" (comah 689 to 690). Change control covers "all changes in plant,
  processes and process variables, materials, equipment, procedures, software", "permanent, temporary and urgent
  operational changes, including control of overrides/inhibits"; each site needs guidance on "the difference
  between like-for-like replacement and a change" (report 2668 to 2678). A review is made for whatever is not a
  replacement in kind (csb 88 to 92); "Newly installed computer controls need to be calibrated and tested for
  functionality before being used in a unit startup"; "Critical safety devices must not be bypassed during
  troubleshooting" (144 to 148). In one case a control system was replaced and the review, the calibration and
  the training were left out; remote access can start "unexpected operations"; a learning system in direct
  control "should be considered novel" [account for these three].
- In the kit, as rules it could follow: a guard switched off is switched off by a named rule, shown as off
  while it is off, and put back; a change to the harness that is not like-for-like has its guards proved again
  (planted faults) before the next job starts; guards are not bypassed while a fault is being looked for.
- Law carried: none numeric.
- Condition carried: a line between like-for-like and a change that a program can draw: not given by the texts
  ("Each site needs guidance").
- Size carried: none.
- Group: new: enforcement outside the model (touches 3, point 6, and 8, point 4).
- Competes with, depends on: competes with a session that may switch a hook off to get on; S6b-37 (the review
  before a start) is where it is applied.
- Opened: comah 666 to 709; report 2665 to 2689; csb 76 to 123, 144 to 148.

### S6b-35. Sizing protection for many items: a coarse screen over all, the exact method for the few that screen high
- From: ACC-O6: O6-23, O6-24, O6-25, O6-26, O6-27, O6-30 (pfd lines 175 to 268, 523 to 625).
- In the field: five methods are offered, from a qualitative graph to a quantitative analysis; all "require
  some degree of tailoring" and training "before they can be used successfully" (pfd 175 to 189). The coarse
  one: "It is inevitable that a method with 5 parameters ... each with a range of an order of magnitude, will
  produce a result with a range of 5 orders of magnitude"; it is "calibrated on a conservative basis", and is
  fit "when a number of functions protect against different hazards, which are themselves only a small proportion
  of the overall total hazards, so that it is very likely that under-estimates and over-estimates ... will
  average out when they are aggregated"; functions found at level 2 and above carry capital and running costs and
  are "re-assessed using a more refined method" (539 to 554). It fails for functions that act after the event:
  demands "1 in 1,000 to 10,000 years", "off the scale", outcomes "potentially random" (254 to 265). The exact
  one, with trees, "does not provide an absolute indication of the residual risk"; its precision "may be an
  illusion" [ACC-O6]. Sizes: of 300 functions on a typical platform, none at levels 4 and 3, 1 at level 2
  (0.3 %), 18 at level 1 (6.0 %), 281 with none (93.7 %) (202 to 212, columns shifted, read so that counts and
  shares agree); a requirement of level 3 or 4 "indicates a serious need for redesign" (198 to 214). Rates:
  "approx. 25 functions assessed per day" by graph, "approx. 5" by the layer analysis; under 10 functions, the
  layer analysis alone (610 to 618).
- In the kit: sizing the looks per place over a job of many places. A rule it could follow: every place gets a
  coarse score from a few factors a program reads off the map (its reach, its kind, how new, what a fault there
  holds up); only places that score at two looks or more get the sum of S6b-28; a place that would need three or
  more is taken as a sign that the place itself is to be changed (its size, its margin).
- Law carried: a score of n factors, each an order wide, is n orders wide; its errors cancel only when every
  item is a small share of the whole; so it is set on the safe side and the high scorers are done again.
- Condition carried: many items, each a small share: met for a large job, broken for a job of a handful of
  places and for the spanning piece (the field's after-the-event functions have their counterpart in the whole
  check and the hand-back gate, where the coarse screen is unfit).
- Size carried: the exact method five times dearer per item; in the field's case needed for 1 item in 300, or
  19 in 300 if every rated one is done. For the kit: none.
- Group: 3 (point 2); touches 4 (the funnel) and new: how the kit's sizes are computed.
- Competes with, depends on: competes with one count of looks for all places of a kind; S6b-5 is the same
  two-stage form for a design.
- Opened: pfd 150 to 214, 254 to 337, 537 to 554, 606 to 625.

### S6b-36. Whether the guards are still alive: counts of what they depend on, reported by exception
- From: FIELD-CHEMISTRY: A3-024, A3-025 (K13 item 8; report lines 2143 to 2186, 4107 to 4487).
- In the field: "Active monitoring provides feedback on performance before an accident or incident, whereas
  reactive monitoring involves identifying and reporting on incidents" (report 2150 to 2153); sites develop
  "leading and lagging performance indicators" (2158 to 2159). Why: injury rates "were not predictive of process
  safety performance" (2163 to 2165); audit intervals "can be too infrequent to detect rapid change", or verify
  "that the right systems are in place rather than ensuring that systems are delivering" (2177 to 2180); failures
  "frequently surprise senior managers, who believed the controls were functioning as designed" (2183 to 2186).
  For each control: its outcome and one lagging indicator; then its critical elements, chosen by "Which
  activities or operations must be undertaken correctly on each and every occasion? Which aspects of the system
  are liable to deterioration over time? Which activities are undertaken most frequently?" (4225 to 4231), with
  leading indicators on those. "As success should be the normal outcome then choosing a negative metric guards
  against being swamped by data (reporting by exception)" (4213 to 4215). Sizes: none.
- In the kit: per guard, a lagging count (faults of its kind found later) and leading counts (was it run on
  every place; was its planted-fault proof done on time). A rule the kit could follow: the counts that come free
  (tokens, passes, time) are not taken as signs that the guards work; only exceptions are reported.
- Law carried: none numeric; the three questions as the test of which elements to count.
- Condition carried: met; all of it is a program's work.
- Size carried: none.
- Group: new: measuring the result (touches 3, point 6).
- Competes with, depends on: depends on S6b-29 (the proof it counts).
- Opened: report 2143 to 2186, 4205 to 4235.

## Group 8. State outside the worker: starts and hand-overs

### S6b-37. Starts and stops: a small share of running time, most of the incidents
- From: FIELD-CHEMISTRY: A2-042, A2-043, A2-044, A2-045, A2-046, A2-048, A2-049, A2-050 (K6; csb lines 5 to 37, 47 to
  55, 76 to 123, 144 to 148; lore lines 6 to 49, 66 to 98).
- In the field: "A startup is a planned series of steps to take a process from an idle, at rest, state to normal
  operation" (csb 9 to 10); such periods "involve many non-routine procedures" (6 to 8). Sizes, as the digest
  cites them: "a majority of process safety incidents occur during a plant startup, even though it represents
  only a small portion of the operating life"; incidents "occur five times more often during startup than during
  normal operations"; "50 percent" in refining come in start-ups, shut-downs "and other events that infrequently
  occur" (5 to 6, 14 to 20). Why: rapid changes strain the equipment, and "the lack of routine, competency and
  inadequate training" (lore 9 to 12). Cases: twelve hours after an aborted start, "an unusually large amount of
  partially reacted material" left in a catch vessel went on reacting and blocked its vent (csb 25 to 34); a
  column "thought to be isolated" [account]; a shift leader "convinced that the valves were closed", who, when
  "the display in the control room showed that the valves were open ... insisted that the reading was wrong"
  (lore 36 to 39), with no log entry and a procedure "used sometimes as a check list but no signature" (46 to
  48); leaks at every start that "became the new 'normal'" (27 to 28). Rules drawn: procedures "in checklist
  format and signed off at each step" (75 to 76); every critical device verified in position before the start
  (77 to 78); a pre-start-up review, completed (csb 83 to 84); a stop that sends the decision upward "when safe
  opening conditions ... cannot be verified" (108 to 111); no reliance on "a single block valve", and "For
  equipment placed in 'standby mode' continue to monitor critical parameters" (116 to 122); anomalies
  investigated "instead of normalizing" (lore 69 to 70); status logged and checked at shift change (80 to 81).
  No sequencing method is given.
- In the kit: every start of a worker is a start-up, and one-request workers have a start per request
  (`TRANSFER.md` group 8, point 4). Rules a program could follow before each start: a signed list of
  preconditions (the prefix present and byte-identical, the base version, the claim); leftovers of an aborted
  attempt cleared (half-made copies, stale claims); a worker or claim left "on standby" either released or
  watched; a reading by a program stands against a model's statement until it is checked; an oddity at a start
  is looked into, not retried until it passes.
- Law carried: incidents = starts x the share of incidents per start + running time x the rate while running;
  the field puts the first rate at five times the second. For the kit both are unknown; what the law predicts is
  that cutting work into more starts raises faults unless the share per start is driven down by the list.
- Condition carried: the field's causes are thermal strain and people out of practice; neither holds for a
  request. What holds: state left by an earlier attempt, and a belief not checked against a reading.
- Size carried: the 5 and the 50 % are citations in a digest. For the kit: faults per place by position in a
  worker's life (first request against later ones) and after an aborted attempt, to be counted.
- Group: 8 (point 4).
- Competes with, depends on: competes with S6b-9 and group 1 (more, smaller starts); S6b-34 supplies the review.
- Opened: csb 1 to 40, 76 to 123, 144 to 148; lore 1 to 49, 66 to 98.

### S6b-38. Hand-over: the risk is two pictures of one state; a record built from what the incoming side needs, and a cross-check by it
- From: FIELD-CHEMISTRY: A2-052, A2-053, A2-054, A2-055 (K7; common3 lines 16 to 74), A3-030, A3-033 (K7 added, items
  4 and 7; report lines 1997 to 2064; page lines 45 to 83).
- In the field: "Miscommunications and misunderstandings are most likely to occur when the parties
  communicating have a different understanding of the current state of the process. More time will be needed
  ... when such differing 'mental pictures' exist" (common3 30 to 32). What goes wrong: missing, unnecessary,
  inaccurate or variable information, "Failing to carry forward information over successive shifts" (24 to 29).
  Highest risk: maintenance that "continues over a shift change"; "safety systems ... over-ridden"; deviations
  from normal working; "a lengthy absence"; between experienced and inexperienced staff (50 to 54). Effective:
  face to face, "Two-way - with both participants taking joint responsibility ... via verbal and written means,
  based on a pre-determined analysis of the information needs of incoming staff" (64 to 67); key information
  specified, the unnecessary cut, repeated in two media (35 to 40). Three elements: "a period of preparation by
  out-going personnel"; the exchange; "cross-checking of information by in-coming personnel as they assume
  responsibility" (page 49 to 51). "Many accidents have occurred because of failure of communication at shift
  handover, the majority of these involved planned maintenance work" (52); the structural remedy: "plan
  maintenance work to be completed within one shift, thereby eliminating the risk" (common3 61 to 62). Sites that
  "relied on event-type logs or unstructured logs" did not specify what had to be told (report 2010 to 2011); the
  standard specifies it by position: movements under way and planned, "control systems bypassed", equipment out
  of use, "isolations in force", "trips defeated", alarms and actions taken, modifications (2020 to 2032), and
  what must "be carried forward across successive shifts" (2035 to 2036). With control moved to a central room
  "operators can lose their previous (hands-on) overview" (page 83). Sizes: none.
- In the kit: the record that passes between workers. Rules it could follow, beyond the record's "no hand-over
  inside a unit" (`TRANSFER.md` group 8, point 3): (i) its fields are fixed per kind of worker and come from what
  the successor's first decision depends on; a log of events in order is the weak form; (ii) it has the field's
  fixed entries: work under way and planned, guards bypassed, what is out of use, claims in force, alarms and
  what was done, changes; (iii) the incoming side cross-checks before it acts, by a program (the base version,
  the files changed, the state of the tests, set against the record); (iv) entries that last over several
  hand-overs are carried forward by rule.
- Law carried: none numeric. The field's list of highest risks carries as where a hand-over is to be avoided or
  double-checked: work that runs across it, a guard overridden, a deviation, a long absence (a session taken up
  again after an idle time or a compaction), strong to weak.
- Condition carried: two-way exchange: broken; a successor cannot question a worker that has ended. The
  cross-check against the work stands in for it.
- Size carried: none in either text.
- Group: 8 (points 1 and 3).
- Competes with, depends on: competes with a free-text summary as the hand-over; S6b-39 is the same exchange
  between two parties that both stay.
- Opened: common3 16 to 74; page 45 to 83; report 1997 to 2064.

### S6b-39. A transfer between two parties: the receiver holds the stop, agrees in writing first, checks early, and silence stops the sender
- From: FIELD-CHEMISTRY: A3-027, A3-028, A3-029 (K7 added, items 1 to 3; report lines 733 to 735, 1173 to 1177, 1206
  to 1266, 1317 to 1319, 1343 to 1371).
- In the field: "Shut down of product flow ... should not depend solely upon systems or operators at a remote
  location. The receiving site must have ultimate control" (report 733 to 735); the receiver "positively
  confirm[s]" that it can receive and that it can "initiate emergency shutdown" (1174 to 1177). Three stages: a
  shared written description (batch number, grade "in agreed terms", "the amount to be transferred, stating
  units", expected rates, start and end times, abnormal conditions, the named sender and receiver, "the
  arrangements for receiving terminal to stop the flow", the target tanks), signed and returned by the receiver;
  a spoken confirmation of the key details with the receiver's permission to start; a procedure for significant
  change, "recorded in writing by both parties" (1216 to 1266). During the transfer: "initial verification that
  the fuel movement phase is as expected ... after around 15-20 minutes", confirmed to the sender; "If 'No' it
  should be treated as an abnormal situation" (1345 to 1350); then "continuous verification at set periods
  (within defined tolerances)", "necessary to check that the 'mental model' is correct or if there has been an
  unexpected change (eg ... a measurement error due to a stuck instrument)" (1353 to 1357). The transfer stops
  when "no confirmation of tank changeover is received when expected" (1317 to 1318). It applies wherever one
  party controls the supply and another the receiving end, inside one business too (1206 to 1208). Sizes: the
  first check at 15 to 20 minutes of a transfer of about 12 hours (3137 to 3420 [account for the 12 hours]),
  about 2 to 3 % of its length [mine]; in the worked site levels are cross-checked "at the start of a transfer,
  again after 15 minutes, then subsequently every hour" (3265 to 3266).
- In the kit: the sender is whatever hands out and proposes (the dispatcher and its workers), the receiver is
  the landing side. Rules it could follow: the landing side holds the stop (the record has it); before a round a
  short record says what will be sent (pieces, their sizes with units, the expected rate and end) and the
  landing side confirms it can take it and can stop it; a first check, after the first few results and before
  the width is spent, that results are as expected; then checks at set periods against stated tolerances; the
  sender stops when an expected confirmation does not come.
- Law carried: the stop on absence of a confirmation (not on the presence of an alarm). The first check at 2 to
  3 % of the expected length.
- Condition carried: two parties with separate views: met where the dispatcher and the landing are separate
  programs; where one program does both the field asks "an equivalent standard of control" (1209 to 1210).
- Size carried: 2 to 3 %; the periods after it are set from rates and capacity, which the kit has to measure.
- Group: 8 (touches 5 and 10).
- Competes with, depends on: competes with spending the whole width at once (group 1) by the delay of the
  first check; S6b-20's levels are the receiver's margins.
- Opened: report 728 to 735, 1173 to 1177, 1206 to 1266, 1317 to 1319, 1343 to 1371, 3252 to 3389.

### S6b-40. Work handed out: the one who hands it out keeps the means to judge what comes back
- From: FIELD-CHEMISTRY: A3-031 (K7 added, item 5; report lines 2084 to 2142).
- In the field: a company that contracts out safety-critical work "should ensure that it remains an
  'intelligent customer'. In other words, it should retain adequate technical competence to judge whether, and
  ensure that, work is done to the required quality and safety" (report 2088 to 2090); it keeps "the capability
  within [its] own organisation to understand and take responsibility" (2092 to 2094). Without it: "procuring
  poor safety advice or wrongly implementing advice received", "not recognising that significant plant
  degradation or safety-critical events are arising" (2103 to 2110). Memory is lost by turnover, by what was not
  recorded, and by what exists and is not known to exist [account]. Sizes: none.
- In the kit: the side that hands work to workers (the dispatcher and whatever judges returns). A rule it could
  follow: no work is handed to a worker whose result nothing on the handing side can judge. The strongest tier's
  work is the case in point: no stronger look exists, so its judge is a program's check or nothing.
- Law carried: none numeric.
- Condition carried: a check exists: the record's standing limit (work whose worth is judgment).
- Size carried: none.
- Group: 3 (touches 8 and 6: the strength cascade of S6b-1 meets the looks of group 3 here).
- Competes with, depends on: competes with routing the hardest places to the strongest tier without a check;
  depends on S6b-28.
- Opened: report 2084 to 2110.

### S6b-41. The recipe knows the process and the equipment knows itself: a released master, one run from one instance, parameters at three scopes
- From: FIELD-CHEMISTRY: A3-086, A3-087, A3-088, A3-089, A3-090, A3-091, A3-092, A3-093, A3-094 (K16; copadata lines
  62 to 120, 170 to 198, 245 to 346, 368 to 451, 538 to 544).
- In the field (a vendor's account of a standard): "A principal element ... is to separate the process control
  from the equipment control"; equipment loops "know how to control their own hardware" and "are not linked
  together into a process"; the recipe's phases "link to each equipment loop" and are joined "with a defined
  start sequence, process logic, and process parameters" (copadata 63 to 74). Loops are "designed to run at the
  equipment designed maximum", so "the recipe can define any process configuration, within the maximum design
  limits"; a change of process "requires no change to the equipment design. Only the recipe needs to be
  validated" (75 to 81). Phases group into operations and recipes (84 to 86). "Once the Master Recipe has been
  tested, it can be released"; "A Control Recipe is generated from a released Master Recipe. Each Control recipe
  can be executed only once, so that each production batch is traceable to this unique instance" (92 to 95), with
  "a specific execution recording" (432 to 433) and an outside identifier for the job (444 to 448). The two stay
  in step by a state model: "The states ending in 'ING' are transient states ... which request a state change";
  the equipment "carries out the necessary equipment logic" and then reports the settled state, in which the
  engine "waits ... until requested" (103 to 110). Who decides "done" can sit on either side (170 to 175).
  Parameters at three scopes: fixed at engineering; "Changeable in the Master Recipe"; "Changeable in the
  Control Recipe", for what is known only when the batch is made (186 to 198). A unit is reserved for one recipe
  while a phase of it is active, or by explicit allocation and release (335 to 346). Allowed flow elements,
  events with reactions, and manual steps stored inside the record are [account]. Sizes: none. It gives no
  account of what goes wrong when the two controls disagree [account].
- In the kit: the description of a job (which places, in what order, with what parameters) against the workers'
  own conduct (how a worker of one form does one place inside its limits). Rules it could follow: a change of
  job changes the description only, and only the description is tested again; a description per kind of job is
  tested and released, and a run is made from a released one only, once, with its own record; parameters at
  three scopes (with the worker's form; per kind of job; per run); a request for a change of state is not taken
  as the change: the dispatcher waits for the settled state to be reported; a thing two runs need is reserved
  and released by name.
- Law carried: none numeric; a structure.
- Condition carried: worker forms that hold for any job inside their limits: an assumption until a form's
  limits are measured (the pass share by kind of place, Q8).
- Size carried: none.
- Group: new: the job's description kept apart from its running (touches 2, released before use, and 8).
- Competes with, depends on: competes with a plan made anew by a model for each job (`TRANSFER.md` section 5,
  row 11, the planner's side); a neighbour of S2's block of the same group.
- Opened: copadata 62 to 120, 170 to 198, 329 to 346, 425 to 451.
