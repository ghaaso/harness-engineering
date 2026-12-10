
## Group 5. Control: layers of simple loops, the rate set at the bottleneck

### S6b-17. Layers apart in time scale, each writing the set points of the one below; why not one controller for everything
- From: FIELD-CHEMISTRY: A2-074, A2-075 (K11 items 1 and 2; paper lines 18 to 36, 162 to 173; course 1 lines 197 to
  201, 215 to 239); ACC-O6: O6-3 (11-03 lines 73 to 80).
- In the field: "A chemical plant may have thousands of measurements and control loops"; the control system is
  "divided into several layers, separated by time scale": scheduling (weeks), site-wide optimisation (days),
  local optimisation (hours), supervisory control (minutes), regulatory control (seconds); "The layers are linked
  by the controlled variables, whereby the setpoints are computed by the upper layer and implemented by the lower
  layer" (paper 18 to 35). One central optimiser fails on: "Model not available", "Optimization complex", "Not
  robust (difficult to handle uncertainty)", "Slow response time" (course 1, 221 to 226); "Most (all?)
  large-scale engineering systems are controlled using hierarchies of quite simple controllers ... 100's of loops
  ... on-off + PI-control + nonlinear fixes + some feedforward. Same in biological systems" (231 to 239).
  Stabilising "doesn't 'use up' any degrees of freedom", since its set point is there for the layer above, "But
  it 'uses up' part of the time window" (198 to 201). Between two loops in cascade: "a hierarchy of information
  must be maintained"; the "Response period of the primary loop has to be at least 4 times larger than the
  response period of the secondary loop"; "If set up in reverse order, there will be a large propagation of
  error" (11-03, 74 to 80).
- In the kit: the settings of a run fall on layers by how fast they act. For illustration [mine]: per request
  (seconds: the lap timer, the claim, the retry); per round (minutes: starts against free capacity, what is given
  up); per job (tens of minutes: the cut, the floor, variants per kind); per window (hours: which jobs run). A
  rule the kit could follow: each layer only writes set points of the layer below and reads its measures, and
  adjacent layers are at least four times apart in response time.
- Law carried: the factor of four between adjacent layers. With a request of about half a minute (the record's
  illustration) the layers above it act no faster than every 2, 8 and 32 minutes; a five-hour window is 600
  requests long, between 4^4 and 4^5, so at most four layers of loops fit between a request and the window [mine].
- Condition carried: time scales that separate: met between a request and a window. Broken where one reading
  serves two layers at the same pace (the meter read by both the round and the job). Not known: the delay of the
  meter's reading, which sets the fastest layer that can use it.
- Size carried: the factor 4; the field's five layers span seconds to weeks.
- Group: 5.
- Competes with, depends on: competes with one program that recomputes every size from every rate on each event
  (`TRANSFER.md` section 5, row 9); S6b-13 gives the time constants; S6b-23 says when layering costs nothing.
- Opened: paper 18 to 36; course 1, 195 to 201, 213 to 240; 11-03, 73 to 80. Paper 162 to 173 was opened by the
  transfer record.

### S6b-18. The procedure, top-down then bottom-up, and the count of degrees of freedom
- From: FIELD-CHEMISTRY: A2-076, A2-077, A2-090, A2-091 (K11 items 3, 4, 14 and 15; paper lines 61 to 72, 193 to 235,
  751 to 757; course 1 lines 298 to 328).
- In the field: top-down: the objective as one cost with constraints; the degrees of freedom and the optimum
  for the expected disturbances; the primary controlled variables; where the production rate is set. Bottom-up:
  the regulatory layer, the supervisory layer, the optimising layer, validation [account for the table]; it "is
  generally iterative and may require several loops through the steps" (paper 70 to 72). Law of the count:
  "Nss = Nvalves - N0ss - Nspecs", N0ss being inputs with no steady-state effect and outputs with none "that need
  to be controlled (e.g., liquid levels)"; "No. of primary CVs = No. of steady-state DOFs" (course 1, 314 to 326).
  The free ones are those left after the active constraints (paper 194 to 216). "If a manipulated variable
  saturates, then it is effectively lost as a degree of freedom" (233 to 235); too few are mended "by adding
  equipment", a bypass or "a surge tank" (225 to 230). The example of 11 inputs, 4 levels and 7 degrees is
  [account]. It depends on finding the active constraints, which "A good engineer can often guess" (course 1,
  298). The author: "more work is needed in order to understand how to decompose and coordinate the layers"
  (paper 755 to 757).
- In the kit: a rule it could follow: before set points are chosen, count them. Settings a program can move,
  less those spent on holding a stock at its level, less those at a limit, is the number of things that can be
  held at a chosen value.
- Law carried: as printed, with valves read as settings and levels as stocks. For illustration [mine]: nine
  settings (requests at once, variants per kind, tier per kind, piece size, lap multiple, tries, prefixes kept
  live, check slots, ready stock per free slot), three stocks to hold (ready places, places in redo, live
  prefixes) leave six; with requests at once at the meter's limit and the check slots full, four are free. A
  design that names more held variables than that has named some twice.
- Condition carried: a single cost. The kit has seven measures (CLAUDE.md), not one; the procedure starts only
  after they are put on one scale, and no text read says how. A steady-state model: not had.
- Size carried: none beyond the count.
- Group: 5 (touches new: how the kit's sizes are computed).
- Competes with, depends on: S6b-19 fills the free degrees; S6b-24 says what happens when a setting saturates.
- Opened: paper 61 to 72, 193 to 235, 751 to 757; course 1, 296 to 330.

### S6b-19. What to hold constant: the active limits first, then variables whose constant set point loses little; when an optimising layer is not needed
- From: FIELD-CHEMISTRY: A2-078, A2-088, A2-089, A2-100 (K11 items 5, 12 and 13; K12 item 6; paper lines 241 to 324,
  616 to 637; course 1 lines 359 to 414, 549 to 563, 681 to 721; course 5 lines 349 to 351, 660 to 667, 942 to 949),
  A2-023 (K3 item 4; MIT line 778).
- In the field: first "Control active constraints"; then, for the free degrees, "Select unconstrained
  controlled variables so that with constant setpoints the process is kept close to its optimum in spite of
  disturbances and implementation errors" (paper 249 to 255). Law: the loss is L = J(u, d) - Jopt(d);
  "Self-optimizing control ... is achieved if a constant setpoint policy results in an acceptable loss L (without
  the need to reoptimize when disturbances occur)" (256 to 261); "The main issue here is not to find the optimal
  setpoints, but rather to find the right variables to keep constant" (262 to 264). Four requirements: the
  optimal value "insensitive to disturbances"; "easy to measure and control"; "sensitive to changes in the
  manipulated variables. Equivalently, the optimum ... should be flat"; several such variables "independent"
  (298 to 310). Locally: "maximize the minimum singular value of the appropriately scaled steady-state gain
  matrix", "a local analysis" (313 to 324). "NEVER try to control a variable that reaches max or min at the
  optimum - In particular, never try to control directly the cost J": below the minimum "Gives infeasible
  operation", above it "Forces us to be nonoptimal" (course 1, 716 to 721). The aim: "Move optimization into
  control layer" (367); the runner holds heart rate, not speed (391 to 407). An optimising layer recomputes set
  points "about every hour or so" and "is costly in the sense that it requires a detailed steady-state computer
  model to be maintained and continuously updated. If the active constraints do not change, and we are able to
  find good self-optimizing controlled variables, then RTO gives little benefit and should not be used" (paper
  625 to 634); it is not needed when one "Can 'easily' identify change in active constraints" and "For each
  operating region there exists self-optimizing variables" (course 5, 947 to 949). Sizes: regions by which limits
  are active number at most 2^nc; with 5 limits 32, then 16 (one always active), 15, "In practice = 8" (course 1,
  550 to 558); "Only neighboring switches need to be considered" (course 5, 350 to 351). A change of price "Must
  be handled by 'feed forward' since [it does] not affect the process" (course 5, 661 to 662). An optimum sought
  by a zero gradient may be missed, since it often sits on a limit: "you may not find an actual optima" (MIT 778).
- In the kit: the candidates are the record's (`TRANSFER.md` group 5, point 5): ready places per free slot, the
  number of places in redo, the wait at the check as a multiple of one check's time. A rule the kit could
  follow: each candidate is kept only if its loss, at a constant set point across the disturbances a job meets
  (its size, its mix of kinds, a drift of the pass share, the meter's state), is small against re-computing; the
  job's cost itself is never a held variable.
- Law carried: L_c = J at constant c under d, less J re-optimised for d; the four requirements as tests. The
  count of regions: the kit's limits (the meter, a count limit on requests, check slots, the spanning piece,
  the machine's memory) are five, so at most 32 regions, fewer in practice, and only switches between neighbours
  need a rule [mine]. Holding "tokens per place" at a value under what is reachable is the field's infeasible
  case.
- Condition carried: a model good enough to find the active limits and to compute the loss: not had. The
  singular-value rule needs gains that are unmeasured.
- Size carried: none for the kit. The field's rule of preference (constants where the loss is acceptable)
  carries as the test of `TRANSFER.md` section 5, row 9.
- Group: 5 (point 5).
- Competes with, depends on: competes with sizes recomputed from rates on every job (row 9); depends on S6b-18.
- Opened: paper 241 to 330, 596 to 684; course 1, 357 to 416, 547 to 565, 679 to 722; course 5, 347 to 368, 658 to 667,
  940 to 951; MIT 776 to 833.

### S6b-20. Back-off from a hard limit, and margins as rate times response time, level by level
- From: FIELD-CHEMISTRY: A2-079 (K11 item 6; course 1 lines 598 to 655), A3-022, A3-023 (K13 item 7; report lines 848
  to 1034, 3821 to 3991).
- In the field: "If constraint can be violated dynamically (only average matters): Required Back-off =
  'measurement bias'"; if it cannot, "Required Back-off = 'measurement bias' + maximum dynamic control error"
  (course 1, 605 to 608). Worked: purity at least 95 %, bias 1 %, control error 2 %, set point 98 %; into a
  large mixing tank 96 %, "because it averages out" (643 to 654). "Squeeze and shift": "Reduce variance
  ('Squeeze') and 'shift' setpoint" (625 to 628); at a bottleneck "Back-off = Lost production" (636 to 638).
  Margins in a tank: "High level alarms and operator or automatic actions must be adequately spaced" (report 850
  to 851); three response times, each the worst pairing of filling rate and time to act: normal fill level to
  high alarm, high alarm to the independent high-high level, high-high to overfill (994 to 1023). At the last
  "It should be assumed that the action taken to respond to the [high alarm] has not been successful" (996 to
  998), and "The remote and automatic systems must now be assumed to have failed - even if they appear to be
  working" (1031 to 1032). The high alarm "is NOT used to control routine filling (filling should stop before the
  alarm sounds)" (904 to 905); the normal level is "sufficiently far below" it "to avoid spurious activation"
  (909 to 911). The time is a walk-through of the task plus "additional delays due to uncertainty, hesitation or
  communications problems" (951 to 956), "recorded in writing" (1005 to 1006). Sizes: 2 minutes to a full stop at
  1,200 cubic metres an hour is 40 cubic metres, 0.08 m of height; 5 minutes is 100 cubic metres, 0.2 m; the
  normal level a further 0.2 m down, 0.48 m below overfill (3849 to 3851, 3863 to 3864, 3931 to 3933); a company
  without a trip uses a measured 10 minutes for each gap, 0.4 m each (3962 to 3973).
- In the kit: the token window is a hard limit read with a bias and a delay. A rule the kit could follow: three
  levels under the limit, each gap the spend rate times its own response time, the lower response taken as failed
  when the upper gap is sized: the level where starts stop in ordinary running (never the alarm); the level
  where a program sheds what may be given up (S6b-24); the level, read by a second path, where no further
  request is sent.
- Law carried: back-off = reading bias + spend rate x (reading delay + time to stop). A request cannot be
  called back once sent, so the time to stop is the longest request in flight. The record's two intervals give
  the rate: 43 points in 10 minutes, 4.3 points a minute, and 27 points in 14 minutes, 1.9 a minute
  (`TRANSFER.md` Q2) [record]; every minute of delay plus stop is then 2 to 4 points of back-off at such a load
  [mine]. "Squeeze and shift": a steadier spend (equal pieces, a held width) lets the set point move toward the
  limit.
- Condition carried: a hard limit: met for the five-hour window. Whether any of the plan's limits is of the
  kind where only the average matters is not known. The second path for the top level: not had (one meter).
- Size carried: for illustration, a delay of 1 minute and a stop of 2 minutes at the record's reader load is
  about 13 points; at a load that spends the window evenly over five hours (100 points in 300 minutes) it is 1
  point [mine]. The meter's delay is the record's measurement 6.
- Group: 5 (point 4).
- Competes with, depends on: competes with running close to the limit for throughput (the back-off is lost
  work); S6b-14's cliff is another limit to be set back from; depends on S6b-29 (a level that is never reached is
  never tested).
- Opened: course 1, 596 to 657; report 848 to 860, 900 to 920, 945 to 960, 990 to 1034, and the lines of 3821 to
  3991 that hold the worked figures.

### S6b-21. The rate set at the bottleneck, stocks held outward from it, and where variation is let go
- From: FIELD-CHEMISTRY: A2-080, A2-081, A2-083, A2-099 (K11 item 7; K12 item 6; paper lines 294 to 402; course 5
  lines 551 to 570; course 7 lines 96 to 109, 301 to 366, 537 to 540).
- In the field: inventory is held "using the outflow downstream of the location where the production rate is
  set, and using the inflow upstream of this location" (paper 307 to 314). The rate is "commonly assumed to be
  set at the inlet" because structures are decided at design, where the feed is fixed; "during operation the
  feedrate is usually a degree of freedom" (323 to 329). Rule: "Identify the main bottleneck in the plant by
  optimizing the operation with the feedrate as a degree of freedom ... Set the production rate at this
  location" (377 to 380). With a given feed rate the loss from adjusting the rate at the bottleneck by an outer
  loop "is usually zero, as deviations ... can be averaged out over time, provided we have storage tanks" (385 to
  392). "If it moves to another unit, then reassignment of level loops is probably unavoidable" (399 to 402).
  The bottleneck is the "Last constraint to be reached as we increase throughput"; the rate setter is "close to
  bottleneck. Reason: Avoid 'long loop' (and resulting backoff)"; "Never do inventory control across" its
  location (course 5, 557 to 570). The course's plant: rate set at the fresh feed, "Long Loop, Large" back-off;
  at the bottleneck, "Negligible back-off" (course 7, 320, 340, 348). Sizes: "174 kmol/h Nominal maximum";
  "CS1 Self regulatory", "CS2 Overfeeding infeasibility"; "136 kmol/h 147.3 kmol/h" (537 to 540): which figure
  belongs to which structure is not legible. Where variation is put: surge levels "Regulate loosely for
  filtering out flow transients"; energy inventories and product quality tightly; production rate "Often 'loose'
  is OK"; recycle circulation regulated "to avoid large drifts" (course 7, 96 to 109).
- In the kit: rules it could follow: (i) the bottleneck of a job is found by raising the width in steps and
  noting which reading reaches its limit last (the meter's rate, the check's queue, the spanning piece); (ii)
  starts are pulled by that stage's free capacity; (iii) stocks before it (ready places, prepared starts) are
  held by what is put into them, stocks after it (passed places waiting to land) by what is taken out, and no
  rule holds a stock on one side by a flow on the other; (iv) variation is let into the ready stock and the
  job's finishing time, and kept out of the window's margin and of what lands.
- Law carried: back-off grows with the delay of the loop that holds the limit. A rate set at the release of
  places while the limit is the check at the far end has a loop one whole passage long; set at the check, one
  check long. No counterpart: the field's storage tanks for product, over which a rate averages out.
- Condition carried: one bottleneck that stays put. In the kit it can move within a job (the spanning piece
  first, then the meter, then the whole check), which is the field's case where re-assignment is "unavoidable".
- Size carried: the field's two structures give 147.3/174 = 85 % and 136/174 = 78 % of nominal [mine], not
  assignable. For the kit: none.
- Group: 5 (point 3).
- Competes with, depends on: competes with S6b-8 (ii) only in appearance: holding the per-worker load is rule
  (iii) here; depends on S6b-15 or S6b-27 to name the bottleneck.
- Opened: paper 241 to 330, 377 to 402; course 5, 549 to 570; course 7, 94 to 117, 299 to 366, 520 to 541. Paper 354 to
  376 was opened by the transfer record.

### S6b-22. A loop with recycle: the snowball, a way out for everything that enters, and build-up as making less removal
- From: FIELD-CHEMISTRY: A2-082 (K11 item 7; paper lines 389 to 394, 706 to 713; course 7 lines 111 to 117, 155 to
  163, 217 to 222); ACC-O1: O1-13, O1-14, O1-45 (catalyst lines 534 to 582, 2165 to 2242).
- In the field: "Fixing the fresh feed rate of a recycled component is NOT a good idea. Possibility of
  overfeeding induced instability"; the recycle rate against fresh feed shows "Snowballing" and "NO FEASIBLE
  STEADY STATES" (course 7, 111 to 116). "Configure control structure to transform recycle rate variability out
  of the recycle loop" (162 to 163). "Plantwide balances close slowly due to recycle"; "Every component must
  find a way out or get consumed" (220 to 222). A purge avoids "accumulation of intermediate trace components
  that have no 'natural' way out" (paper 391 to 394). The other fixing fails too: with the flow inside the loop
  held constant, a small rise in feed makes a component "accumulate ... and operation becomes infeasible" (706
  to 713). Deposits on a catalyst: "rd = rf - rg. If the rate of gasification, rg, is equal to or greater than
  that of formation, rf, carbon/coke is not deposited"; both rates rise with temperature with unlike constants,
  so the sign changes: nothing is deposited below 600 K, a deactivating film forms at 600 to 700 K, and above
  700 K removal wins again: "the 'safe' regions ... are below 600 K and above 700 K" (catalyst 562 to 576).
  Prevention rests on that balance (2168 to 2174) [account]; once the fast form starts, failure comes "within a
  few hours to days" (552 to 554) [account], so "the importance of preventing the onset ... cannot be
  overemphasized" (2223 to 2225) [account].
- In the kit: the redo loop, and every stock that only grows unless something removes it (junk in a window,
  stale entries of a record, claims never released, kept losers). Rules it could follow: (i) one flow inside the
  redo loop is fixed and fresh starts take up the variation (`TRANSFER.md` group 7, point 5), with fresh starts
  free to fall to nothing; (ii) every kind of item that can enter a loop has a named way out (a discard after n
  tries, an expiry); (iii) a stock is run only where its removal is at least its making.
- Law carried: with X the share passing per pass, the recycle is (1 - X)/X times the fresh feed: equal to it at
  X = 0.5, four times at 0.2, nine times at 0.1 [mine]; a pass share that falls as load rises is the snowball. A
  kind with no way out grows linearly however small its inflow. Build-up = making - removal, and the safe
  settings can be two ranges with an unsafe one between them, as in the field.
- Condition carried: the field's counter-case shows a fixed inner flow is safe only if the feed may fall; met
  if a job has no rate it must keep. Not known: how X moves with load (S6b-14).
- Size carried: the ratios above. The field's 600 and 700 K are its own.
- Group: 5 (touches 7, point 5).
- Competes with, depends on: competes with a fixed number of fresh starts per round; S6b-14 is the same loop's
  stability.
- Opened: paper 377 to 402, 706 to 713; course 7, 94 to 117, 153 to 163, 215 to 222; catalyst 560 to 577.

### S6b-23. The lowest layer of simple loops; when a layer below costs the layer above nothing; a count of complexity
- From: FIELD-CHEMISTRY: A2-084, A2-085, A2-086, A2-087 (K11 items 8 to 11; paper lines 403 to 461, 531 to 609, 596 to
  684).
- In the field: the regulatory layer is of "low complexity", single loops, and its aim is to "stabilize" in an
  extended sense, "both modes which are mathematically unstable as well as slow modes ('drift')" (paper 403 to
  412). A good secondary variable is "easy to measure", "easy to control" with "a 'direct', fast and strong
  effect", detects the unstable mode "quickly", and sits "'close' downstream of an important disturbance" (433
  to 446). Inputs "that may saturate" are avoided here (421 to 424). "no degrees of freedom are lost as the
  setpoints ... remain degrees of freedom for the layer above" (457 to 459). Theorem: closing a lower loop
  "introduces no new control limitations" provided its set points "are available as degrees of freedom at the
  next layer", its measurements "are available at the next layer", and its controller "is minimum phase and
  stable" (610 to 621). Loss enters by (A) improper pairing: where the layer above cannot reach the set point,
  pairing on a negative steady-state relative gain with integral action puts an inverse response into what
  remains (638 to 661); (B) an inner loop that "may introduce sensitivity to the disturbance" where there was
  none (677 to 684). A count: complexity = measurements + manipulators + blocks + tunable elements; with n inputs
  and n outputs a full multivariable controller has n^2 tunable elements, n single loops have n (538 to 560);
  "start with a low complexity number ... and increase it until we get acceptable 'stabilization'" (583 to 586);
  finding the best controller of a given complexity is "non-convex and very difficult numerically" (577 to 579).
  Single loops: "tuning may be done on-line", "no or minimal model requirements", "easy to fix and change";
  against them pairing, some loss, and "complicated logic required for reconfiguration when active constraints
  move" (559 to 568). One multivariable controller: no logic and smooth switching; against it a dynamic model,
  difficult tuning, "more sensitive to uncertainty", "less transparent", and "'Everything goes down at the same
  time'" (596 to 609). Under one, the simple loops are "a back-up if [it] fails" (378 to 380).
- In the kit: the lowest layer is a set of single rules, each holding one fast local reading with one setting (a
  lap per place, a lease per claim, a retry count per place, ready places per free slot). A rule the kit could
  follow: every such rule's set point can be moved, and its reading read, by the layer above; a rule whose
  constant is fixed in its code is the field's "final control" and is where loss enters.
- Law carried: the theorem's three conditions as tests of each rule. Loss (B) in the kit's terms: a retry rule
  per place that turns one failing check into a burst of load on the check passes on a disturbance the layer
  above did not feel before. The count: six held variables as single rules are six tunable elements, as one
  joint optimiser 36 [mine].
- Condition carried: stable lower rules without a wrong-way first response: to be checked rule by rule. The
  relative-gain test needs gains that are not measured.
- Size carried: n against n^2.
- Group: 5.
- Competes with, depends on: competes with one program deciding everything at once (the field's multivariable
  controller: smoother switching, everything down together); S6b-24 is the logic single rules need when limits
  move.
- Opened: paper 377 to 461, 531 to 591, 596 to 684.

### S6b-24. When a limit becomes active: a priority list, a pairing that makes most switches need nothing, and three kinds of switch
- From: FIELD-CHEMISTRY: A2-092, A2-093, A2-094, A2-095, A2-098, A2-101, A2-102 (K12 items 1 to 5, 7 and 8; course 5
  lines 302 to 311, 353 to 368, 370 to 508, 815 to 830, 869 to 926).
- In the field: "P1: MV inequality constraints (can never be violated); P2: CV inequality constraints (may
  sometimes be given up); P3: MV or CV equality constraints (may often be given up); P4: Desired throughput
  (give up when reach bottleneck); P5: Self-optimizing variables (can be given up)" (353 to 358). "Pair a
  manipulated variable (MV) that is likely to saturate with a low-priority controlled variable (CV) (can be
  given up)" (364 to 368); then, when it saturates, "Do nothing. Why? Because control of this CV should be given
  up anyway" (501 to 502), apart from anti-windup (398 to 400). Three switches. Output to output: one input,
  "Design one controller for each CV. Switching: Use min/max selector on controller output" (377 to 384). Input
  to input, when the first saturates: split range ("only one input is active for control at a time", 431 to
  433); several controllers with different set points (between 20 and 22 degrees the "Temperature drifts",
  465 to 475); valve position control ("Advantage: No change in control of CV. Disadvantages: Backoff in MV1 and
  control of MV1 can be slow", resting at "95% of max. valve opening", 477 to 486). Input to output: nothing if
  the pairing rule was followed, else an input-to-input switch (499 to 506). A small fast input does the control
  and a large slow one returns it to its "ideal resting value" ("e.g. 5%") (869 to 926). Procedure: define all
  constraints; the relevant combinations and switches; a structure for the nominal point; switching schemes;
  controllers for all cases (302 to 311). Size: of fifteen combinations of four switchable limits, one structure
  with selectors handles most; four lines are marked "NOT handled" (two of them by pointing at the other two:
  two limits in one unit make it the bottleneck) (815 to 830). The old account counts three.
- In the kit: the record has the list (`TRANSFER.md` group 5, point 6). Rules that add to it: (i) a setting
  likely to reach its limit (requests at once, at the meter; check slots) is paired with something that may be
  given up (throughput, excess variants), so that nothing has to act when it does; (ii) one rule per limit and
  the smallest wins: starts allowed = the least of what the meter, the check's queue and the ready stock each
  allow; (iii) when the first setting is exhausted a second takes over in a fixed order, one active at a time
  (variants down to one before the width is cut); (iv) a small fast setting does the holding and a large slow
  one brings it back to its resting value.
- Law carried: the selector (least of the rules' outputs) and the split range (one output spread over two
  settings in order). Valve position control carries with its price: a resting value below the limit is a
  standing back-off (the field's 5 %).
- Condition carried: the number of limits that move stays small; with many, single rules need "complicated
  logic" (S6b-23). In the field's own case some combinations were left unhandled.
- Size carried: 95 % and 5 % are the field's examples; 4 of 15 unhandled.
- Group: 5 (point 6).
- Competes with, depends on: competes with a give-up list worked through by one program in order; depends on
  S6b-19's count of regions.
- Opened: course 5, 300 to 311, 347 to 368, 370 to 487, 497 to 508, 813 to 830, 867 to 926.

### S6b-25. Cascade: a slow true measure sets the set point of a fast proxy; its conditions, its order of bringing up, its failure
- From: FIELD-CHEMISTRY: A2-096 (K12 item 5; course 5 lines 55 to 86, 116 to 135), A3-062, A3-063, A3-064, A3-065,
  A3-066 (K15 items 4 to 8; 11-03 lines 41 to 80, 90 to 101, 120 to 123, 139 to 148); ACC-O6: O6-1, O6-2, O6-4, O6-6,
  O6-7, O6-9, O6-10 (11-03 lines 41 to 72, 90 to 119, 124 to 142, 155 to 169).
- In the field: the output of the outer controller is the set point of the inner. It helps when the "Effective
  delay for y2 is small (compared to for y1)", when "Important disturbances affect y2", when the inner part is
  nonlinear; "Not always helpful... y2 must be closely related to y1" (course 5, 60 to 71). "First tune fast
  inner loop", then the outer with the inner closed (78 to 81). Conditions: "a clear relationship between the
  measured variables", the inner "must have influence over" the outer, the outer's response period "at least 4
  times larger", "The major disturbance ... should act in the primary loop", the outer able to carry a large
  gain (11-03, 75 to 79). Bringing up: the outer to manual, which "will break the cascade and isolate the
  secondary"; the inner tuned "as if it were the only control loop"; then the outer (92 to 95; the worked
  start-up at 98 to 100 puts the flow controller in manual at its second stage, which differs from the steps; both
  as printed). The inner "must be tuned tightly ... otherwise the primary controller will be responding to
  oscillations due to the secondary" (96). Failure: "A cascade system is not to be confused with a fail-safe
  system. The sole purpose ... is to make the system more responsive, not more robust. ... if the master
  controller fails, the entire system will fail too"; redundancy is several masters with a selector, or the
  master by hand, or "an average of previous readings ... to temporarily send a constant signal" (121 to 123).
  Saturation: with the valve fully open "the controller is demanding more ... than it can supply", a likely
  cause being "increased steam demand from other processes"; "the I- part ... would also windup, preventing the
  system from responding"; the repair lets the demand reach the supply's own input (139 to 141). Several inner
  loops under one outer, "the inner most loop ... tuned first"; three levels around a slow analysis (composition
  sets temperature sets flow); seven steps that follow the sign of each change round the loop; the equations
  did not survive the copy [all ACC-O6]. Sizes: the factor 4; with a delay of 100 s in the outer part and an
  inner loop tuned to 10 s, rejection of the disturbance is "much better" and following a set point "slightly
  worse (tauc increased from 100 to 105)" (course 5, 116 to 135).
- In the kit: the slow true measures are faults found later per landed place, the whole check's result, meter
  points per landed place; the fast proxies are the pass share at a place's own check and tokens per request. A
  rule the kit could follow: the slow measure does not move a setting itself; it moves the set point of a rule
  on the proxy, which moves the setting (variants, tier, piece size). Three levels: the job's quality, the pass
  share, the starts.
- Law carried: the five conditions and the factor of four. Bringing up: the inner rule is tuned with the outer
  frozen. On loss of the outer measure the inner set point is held at the average of its recent values; the
  cascade adds response and no safety. When the inner setting is at its limit the outer stops raising its
  demand.
- Condition carried: cannot be known yet whether the proxy is "closely related" to the true measure: how the
  pass share at a place's check goes with faults found later is Q8 and Q10. Met: the proxy is far faster. The
  field's cause of saturation has its exact counterpart: a supply shared with other work (the meter, with
  sessions outside the job).
- Size carried: the factor 4; the 105 against 100.
- Group: 5.
- Competes with, depends on: competes with a slow measure acting on the setting directly; depends on S6b-17 and
  on Q8.
- Opened: course 5, 55 to 86, 116 to 135; 11-03, 73 to 80, 90 to 101, 120 to 123, 139 to 141.

### S6b-26. Feedback, feed-forward and open loop: what each sees and cannot see; a recipe with a trim
- From: FIELD-CHEMISTRY: A2-097 (K12 item 5; course 5 lines 144 to 164), A3-056, A3-057, A3-058, A3-059, A3-060,
  A3-061 (K15 items 1 to 3; 11-01 lines 39 to 47, 59 to 70, 85; 11-02 lines 65 to 132); ACC-O6: O6-5, O6-11, O6-12,
  O6-13, O6-14, O6-15, O6-16 (11-03 lines 81 to 87; 11-01 lines 38 to 110).
- In the field: feedback "obtains data at the process output", so it acts "regardless of what caused the
  disturbance", needs no model, can stabilise, and "can be easily duplicated from one system to another"; but "a
  process deviation occurring near the beginning of the process will not be recognized until the process
  output", "perfect control ... is theoretically impossible", it takes no action ahead of known disturbances
  (11-01, 61 to 62), and "Can cause instability if incorrectly tuned" (85). Negative feedback goes to the set
  point; positive feedback runs away "toward infinity" or "toward zero, which leads to a total blocking"
  [ACC-O6]. Open loop: "the quality of the control system depends entirely upon the accuracy of the implemented
  model" (11-01, 70); it works "on 'faith'" (11-02, 77). Feed-forward acts on a measured inlet disturbance
  through a balance; its repairs are a correction constant found by trial against manual operation, which "will
  not turn out to be constant" in some cases (71 to 72), and compensation for unlike arrival times (74). In
  practice it "is combined with feedback": feed-forward takes the inlet disturbances, feedback "other
  disturbances ... and model uncertainty" (82), "the disturbances within the system" (126); with both, "the
  system is still somewhat able to adjust ... if one mechanism fails since the two loops use different sensors"
  (84). Eight steps of design, among them ranking disturbances by "the effect ... on the controlled variable, the
  frequency and magnitude of variation, and the capital cost and maintenance of the sensor" (108 to 116). Ratio
  with trim: "Use recipe (ratio control = feedforward), but adjust ratio if result is not as desired (feedback)"
  (course 5, 161 to 162). Choice [ACC-O6]: where a limit must not be crossed and two inputs vary measurably,
  feed-forward with feedback; where one monitored variable drifts a little and it is not critical, feedback
  alone. A cascade is closed-loop if any loop in it is; a feedback and a feed-forward loop can both drive one
  inner loop; mixed negative and positive feedback on one vessel held its state better than either [ACC-O6].
  Sizes: none.
- In the kit: feed-forward is every setting computed before a round from what a program reads at the inlet (the
  count and kinds of places from the map, their sizes, the meter's state); feedback is every correction from
  results. A rule the kit could follow: settings start from a recipe per kind of place and a slower rule trims
  the recipe from the measured result; a change of prices (how tokens weigh) enters by the recipe, since it does
  not show in the work (S6b-19).
- Law carried: feed-forward sees only what is measured at the inlet and is as good as its model; feedback sees
  everything and only after one passage. Positive feedback in the kit: more failures, more retries, more load,
  more failures (S6b-14); a winner given more variants each round (the record's group 4) is positive feedback
  and runs to one of the field's two ends unless bounded.
- Condition carried: an exact model: not had; the record notes that stacked estimates err upward
  (`TRANSFER.md` lines 710 to 711). Disturbances measured at the inlet: met for counts and sizes, not for how hard
  a place is.
- Size carried: none.
- Group: 5.
- Competes with, depends on: competes with a plan computed once and run on faith (the open loop); S6b-25 is the
  form that joins the two.
- Opened: course 5, 144 to 164; 11-01, 59 to 62, 66 to 70, 85; 11-02, 65 to 84, 107 to 132.

### S6b-27. Debottlenecking toward a target: the stage in use all the time, improvements in order of ease, guaranteed before theoretical, then rolled back to just meet it
- From: FIELD-CHEMISTRY: A2-025, A2-026, A2-027, A2-028, A2-029, A2-030, A2-031 (K4; dow lines 104 to 130, 141 to 144,
  161 to 230); ACC-O6: O6-17, O6-18, O6-19, O6-20, O6-21 (dow lines 226 to 315).
- In the field: "A piece of equipment that is used all of the time (100% utilization) is clearly the
  rate-limiting step ... Reducing the time in this equipment speeds up the overall process, and increases the
  utilizations in the other pieces of equipment as well" (167 to 169). With several products the limit differs by
  product and, through variability, by batch (182 to 197). The change is aimed at the most-produced product and
  sized to equalise: one unit's time was cut by 45 minutes "so that Product B would take as much time in Unit III
  as in the other Units" (198 to 200). Four types "represent the relative ease": 1 removing slack ("Unnecessary
  wait times for downstream equipment that are coded in to plant control logic"); 2 upgrades, planning and
  scheduling, operating discipline; 3 changes of policy ("combining two steps ... simultaneously", "conversion
  from parallel to sequential operation in the loading sub-process"); 4 new equipment (206 to 223). Improvements
  that "can guarantee a certain improvement" (types 1, 2 by upgrade, 4) are told from those that improve "in
  theory" (discipline, scheduling, type 3), the latter "inherently hard to guarantee, as they involve imperfect
  human involvement" (237 to 243); "we stack guaranteed improvements ... and then implement theoretical
  improvements on top of these" (245 to 247). Eight steps: simulate; find the gap between largest and smallest
  step times on high-volume products; choose the cheapest option that delivers a specific gain; code it in and
  repeat; if the target is not met, report the best, its cost and the shortfall; "Backtrack - Roll back most
  recent set of cycle time improvements"; simulate again while the target still holds; "Use a binary search to
  converge to precise ... recommendations" met "with high probability" (257 to 276), so that "we do not invest
  excessively by overshooting" (253 to 254). The number of replications per scenario follows a cited sequential
  rule from an absolute error, a confidence level and the deviation of initial replications; its symbols are
  lost in the copy (277 to 283). Shared resources: "required resources may be captured by a train making them
  unavailable and causing a delay in the other trains" (111 to 112); a step that holds two vessels counts
  against both (179 to 181). Data: "segregate the independent data from the dependent data to avoid double
  counting ... some wait times may only be a consequence of the processing times" (142 to 144). Sizes: four
  trains; use "in the high 90s" on two (184 to 185); a cap of 45 minutes per unit, after which the next unit is
  improved and still gives a day (298 to 302); nine iterations, five guaranteed, the ninth the roll-back; an
  average of 29.9 days against the 30-day target (292 to 303). Validating the simulation "is often a
  time-consuming step" (163 to 164). The method is called "very generally applicable" on one case (309).
- In the kit: per kind of job, the use of each stage (hand-out, write, a place's check, landing, the whole
  check) from the dispatcher's log. Rules it could follow: the stage busy all the time is the limit, per kind
  of place; a change is aimed at the commonest kind and sized to make that kind's time equal across stages and
  no more; changes go in the four classes, waits written into the harness's own logic first; a change a
  program makes is counted as guaranteed and one that leans on how a model behaves as theoretical, the first
  stacked before the second; when a target (the job's floor, a time) is passed, the latest changes are rolled
  back until it is just met.
- Law carried: use at 100 % names the limit; equalise and stop. The two-phase stack with roll-back and a binary
  search is a rule for choosing sizes with the fewest trials. The field's class 3 has a direct counterpart:
  writing one prefix fully before the requests that read it fan out is "parallel to sequential ... in the
  loading sub-process". Change-overs and cleaning between campaigns correspond to changes of prefix between
  groups of places.
- Condition carried: a simulation validated against history: not had; the kit has a balance on paper (S6b-5)
  and no fitted spread of times (the record's measurement 12). The double-counting rule carries as it stands: a
  place's wait at the check is a consequence of the checks' times and is not a second datum.
- Size carried: the field's 29.9 against 30. For the kit: none.
- Group: 5 (touches new: how the kit's sizes are computed).
- Competes with, depends on: competes with adding capacity first (the field's class 4 is last); S6b-15 names
  the limit by another reading.
- Opened: dow 100 to 130, 141 to 144, 161 to 316.
