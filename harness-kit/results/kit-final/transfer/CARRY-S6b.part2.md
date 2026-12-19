
## Group 7. Conversion per pass as a design variable (the reactor course)

The correspondence used in S6b-9 to S6b-12 is the record's (`TRANSFER.md` group 7, points 1 to 3): a pass of a
worker over open items is the reactor, the share done right in the pass is the conversion, the number of open
items held at once is the concentration. No text states it. Whether the kit's work follows any rate law is the
record's measurement 11 (faults per decision against decisions asked in one request); until then every law below is
a form with unknown exponents.

### S6b-9. One mixed pass against the same work cut into stages in series
- From: FIELD-CHEMISTRY: A2-019 (K3 item 1; MIT lines 1154 to 1163, 1191 to 1227), A3-034, A3-036 (K14 items 1 and 3;
  MIT lines 554 to 600, 662 to 679, 1005 to 1037).
- In the field: in a well-mixed tank the rate is "evaluated at the reactor concentration. This is the same as
  the exit concentration because the system is well mixed" (MIT 564 to 565). Law: Da = (rate at feed conditions
  x volume) / feed; for first order X = Da/(1 + Da); small Da: the "molecule probably leaves before it can react"
  (591 to 600). n equal tanks: outlet = inlet/(1 + Da)^n (675 to 678); one volume cut into n: outlet =
  inlet/(1 + kV/(n v))^n, which "improves productivity: concentration of A in 1st one is higher than would be in
  one large CSTR" (1011 to 1023). Sizes at kV/v = 3: one tank 0.75, ten 0.93, a hundred 0.948, the tube and the
  batch 0.95 (1027 to 1034). The tube "is always a smaller reactor for a given conversion when kinetics are
  positive order" (1155 to 1156). Where the rate first rises and then falls with conversion ("Autocatalytic
  reactions", "exothermic reactions" without cooling, "Product inhibited reactions", 1160 to 1163), a tank first
  and a tube after it need the least volume (1225 to 1227). Conditions: ideal mixing, constant density, one
  temperature [account].
- In the kit: a mixed pass is one in which every item is worked against the whole end state (one large request,
  or a session that re-reads its whole window at each step); stages in series are the same work cut into n
  smaller fresh passes, each starting from what the last left. A rule the kit could follow: where the rate of
  right work rises with the share still open, cut a pass into stages; about ten reach nearly all that any finer
  cut gives.
- Law carried: for the same total effort, first order: 1 - (1 + Da/n)^(-n) against Da/(1 + Da). Ten stages reach
  0.9275/0.950 = 97.6 % of the limit of endlessly many [mine]; the record's "98 %" (lines 1089 to 1090) stands.
  Where work becomes easier once a core exists (the field's self-accelerating case), one mixed pass first and
  staged passes after need the least effort. No counterpart yet: Da, which would be the effort given per item
  times the rate of right work per unit of effort.
- Condition carried: positive order is not shown for any model (measurement 11). Each fresh stage pays a
  start (S6b-12); the field's stages cost nothing to start.
- Size carried: 0.75, 0.93, 0.948, 0.95 for 1, 10, 100 and endlessly many at Da = 3, the field's. The kit's Da
  is unknown.
- Group: 7 (point 2).
- Competes with, depends on: competes with S6b-12 (every stage is a start with its cost) and with group 1's
  optimum of piece size; depends on measurement 11.
- Opened: MIT 554 to 600, 620 to 680, 985 to 1037, 1152 to 1246.

### S6b-10. Which form of pass, by the order of right work and of faults; a load held low by feeding; a product that reacts on
- From: FIELD-CHEMISTRY: A2-020, A2-021 (K3 item 1; MIT lines 779 to 795, 1228 to 1246), A3-039 (K14 item 5; MIT
  lines 933 to 952).
- In the field: with a wanted reaction of order a1 and an unwanted one of order a2 from the same feed, the
  selectivity is r_D/r_U = (k_d/k_u) x C_A^(a1 - a2). "If [a1 > a2], as CA increases, [it] increases - Favors PFR
  because CA starts at CAo then drops whereas CSTR concentrations are always at lower CA"; if a1 < a2, "CSTR
  favored"; if equal, "no CSTR/PFR preference" (1237 to 1246). "For competing parallel reactions, selectivity for
  desired product can dominate the choice" (1228 to 1229). A third form, fed over time: "If a reactant has a
  negative order effect on rate, add in small quantities"; for "A + B -> Desired" and "A + A -> Byproduct",
  "Start with B, slowly feed A" (936 to 945). Yield = conversion x selectivity, "especially important when A is
  expensive" (779 to 790). A product that reacts on "rises in concentration and then falls off as it is converted"
  (794 to 795): there is a best time. Sizes: none; the notes give laws.
- In the kit: C_A is the number of open items of one kind held in one request; the wanted reaction is right
  decisions, the unwanted one faults. Rules it could follow: a1 > a2, a large ordered piece; a1 < a2, one item
  per request against fixed text; equal, the size is free. The fed form: where two like items in one request
  spoil each other (the field's A + A), the shared text stands (B) and the items are fed one at a time (A). A
  passing place that later passes rework has a best number of passes. Yield per pass is the share attempted
  times the share right.
- Law carried: right work over faults goes as (items held)^(a1 - a2). What each symbol becomes is in the block's
  head; the exponents have no value yet.
- Condition carried: the same feed for both reactions holds (one request makes both right work and faults).
  Known orders: broken; they are to be measured.
- Size carried: none in the field, none computable in the kit before measurement 11.
- Group: 7 (points 2 and 6).
- Competes with, depends on: competes with group 1's "a collection of places per request" (`TRANSFER.md` section 5,
  row 7), which wants the load high; depends on measurement 11.
- Opened: MIT 776 to 833, 901 to 952, 1152 to 1246.

### S6b-11. The rate of production, not conversion per pass; what sorts the outflow sets the practical best point
- From: FIELD-CHEMISTRY: A2-022 (K3 item 1; MIT lines 691 to 715, 802 to 828).
- In the field: for a tank of volume V the production is F_B = kV[A]0/(1 + kV/q); it "is maximized when [A]
  takes its maximum value", and as the flow q goes to infinity it goes to kV[A]0, but "Unfortunately, in the
  limiting case of infinite flow rate, the concentration of B in the output solution is vanishingly small" (802
  to 828). The separator and its purity limit set the practical optimum (691 to 715) [account].
- In the kit: a fixed pool of workers makes the most right places per minute when each pass does little of each
  place; the outflow is then mostly not right, and the check that sorts it carries the load. A rule the kit
  could follow: the conversion per pass is set from the check's capacity and cost, not driven up for its own sake.
- Law carried [mine, from the printed law]: with X the conversion per pass, production is (1 - X) of the pool's
  ceiling and the check sorts 1/X places per place landed: at X = 0.1, 90 % of the ceiling and 10 checks a place;
  at 0.5, 50 % and 2; at 0.9, 10 % and 1.1. No counterpart: purity as a hard specification of the separator.
- Condition carried: first order and ideal mixing, not shown. A check that sorts without error is assumed; a
  check's misses are group 3's.
- Size carried: the table above is the law's; the kit's X per kind of place is Q8.
- Group: 7 (points 1 and 4).
- Competes with, depends on: competes with "finish the place in one pass"; the load 1/X on the check is the
  record's 1/(1 - f) seen from the other side; depends on S6b-15 (the check as a saturating pool).
- Opened: MIT 776 to 833.

### S6b-12. The batch cycle: the best time to end a run counts the start-up; batch against continuous
- From: FIELD-CHEMISTRY: A3-037, A3-038 (K14 item 4; MIT lines 839 to 858, 901 to 927, 987 to 1004).
- In the field: a cycle is charge, reaction, discharge, clean; "Pr(Rate of Production) = X_A C_Ao V / (t + t_d)";
  the best reaction time satisfies "(t_optimum + t_d) dX_A/dt - X_A = 0"; "There may be no optimum"; for first
  order, (t + t_d) k e^(-kt) - (1 - e^(-kt)) = 0, solved numerically (910 to 927). The economic question is to
  "Compare economics of further conversion to a different use of equipment" (907 to 908). Batch is marked better
  for small amounts, flexibility, expensive reactants, material that does not flow, and size for a given
  conversion ("concentration stays higher longer"); the continuous tank for no shut-down and cleaning and for
  operability ("Manipulate only one setpoint, steady state") (843 to 858). A comparison of volumes for a
  second-order reaction at 90 % conversion follows (987 to 1004); its lines are damaged in the copy. From the two
  formulas that are legible (989 to 998), with down time equal to reaction time, the batch needs 18 and the tank
  90 in the same units [mine; the old account's "18 against 90" is such a rejoining, not a printed line].
- In the kit: t_d is what a worker costs to start (its prefix read, its record read), X(t) the share of its
  piece done right by t. A rule the kit could follow: a worker's run ends when the progress added per token
  falls to the average progress per token with the start counted (`TRANSFER.md` group 7, point 3).
- Law carried: (t + t_d) dX/dt = X in tokens. For first-order progress with time constant 1/k the best end is at
  X = 0.44, 0.68 and 0.88 for a start-up of 0.2, 1 and 5 time constants [mine: (kt + k t_d + 1) e^(-kt) = 1]. A
  dearer start drives each run further; a start that costs nothing has its best end at once, the shortest runs;
  progress that does not slow has no optimum and the run goes to the end. The record's one instance: "the
  lot-sizing point for a start-up of about 1.2 M and about 20 K a call is about 370 K" (`TRANSFER.md` lines 798 to
  799) [record].
- Condition carried: t_d constant, met for a fixed prefix. Not known: the shape of X(t) for a worker that writes
  code; what a cached prefix read weighs (Q3), which is t_d for a one-request worker.
- Size carried: the three end points above are the law's shape. The marking carries as a condition of form: a
  job of a handful of places, or one of a kind, fits the batch form; a long run of like places fits the
  continuous form held at one set point.
- Group: 7 (point 3).
- Competes with, depends on: competes with S6b-9 (many fresh stages) through the start's cost; S6b-44 (renewal
  of a worn part) uses the same law; depends on Q3.
- Opened: MIT 839 to 858, 901 to 952, 985 to 1037.

### S6b-13. A stock's level is set by making and removal, its response time by removal alone; a delay small against that time is harmless
- From: FIELD-CHEMISTRY: A3-035 (K14 item 2; MIT lines 620 to 661), A3-046, A3-047 (K14 item 9; MIT lines 2093 to
  2182).
- In the field: for one messenger, dC/dt = K_r - (g_r + mu) C; at steady state C = K_r/(g_r + mu); the approach is
  C = K_r/(g_r + mu) x (1 - e^(-(g_r + mu)t)), its time constant "independent of the transcription rate constant
  K_r" (2119 to 2131). For a protein made from it the levels multiply, C_p = K_r K_p/((g_r + mu)(g_p + mu)) (2143
  to 2144). A tank after a start approaches steady state exponentially with characteristic time (residence time)
  /(1 + Da), half way at ln 2 times that (641 to 661). Sizes: messenger half-life in the bacterium about 7
  minutes on average, most proteins hours to days (2159 to 2162); synthesis delays of tens of seconds (2167 to
  2171, the table's columns mixed). "Delay is generally small compared to" the protein's time constant;
  "However, the delay can dramatically destabilize feedback loops" (2179 to 2182).
- In the kit: every stock a dispatcher holds: ready places, places in redo, live cached prefixes, kept losers.
  Rules it could follow: a stock's set point is reached in about one mean stay whatever the making rate, so a
  slow stock is sped up by faster removal, not by making more; a loop that acts on a reading is sized against
  the stock's mean stay.
- Law carried: level = making rate x mean stay; time constant = mean stay (first-order removal). For live
  prefixes with a lapse of five minutes for helper-form workers and an hour for a main conversation (Q4, read
  and not exercised): the stock answers a change of demand in about one lapse [mine]. Two stocks in a chain: the
  levels multiply and the slower one sets the response. At a job's start a pool reaches steady flow with time
  constant (mean stay)/(1 + Da).
- Condition carried: first-order removal. A lapse is not first order: it is a fixed life renewed by each hit,
  so the five minutes is an upper mark, not a time constant. Not known: the delay of the meter's reading.
- Size carried: the field's are its own. For the kit: mean stays per stock are to be read from a run's log.
- Group: 5 (point 9); touches 2 (prepared starts as a stock).
- Competes with, depends on: S6b-17 (layers apart in time scale) and S6b-25 (the factor of four) rest on these
  time constants.
- Opened: MIT 620 to 680, 2093 to 2182.

### S6b-14. Several steady states and which are stable; output that is flat and then falls off sharply
- From: FIELD-CHEMISTRY: A3-042, A3-043, A3-044 (K14 items 7 and 8; MIT lines 1540 to 1547, 1604 to 1649, 1662 to
  1722, 1794 to 1888).
- In the field: in a tank with heat release the removal R(T) is "linear with T", the generation G(T) is "constant
  at high T - not linear with T", and they can cross at three points: "Three steady-state solutions"; "With
  multiple steady states must consider stability" (1627 to 1649). Test: write dz/dt = F(z), expand about the
  steady state, d(dz)/dt = J dz with J the Jacobian; "if eigenvalues ... <0 then stable" (1700 to 1722). To find
  the operating temperature after building is "not a good strategy, for design we want to know ahead of time"
  (1543 to 1546). A growing population in a flow-through tank: at steady state the growth rate equals the
  dilution rate D ("Biological" equals "Mechanical", 1801 to 1806); above D_max = mu_max S0/(Ks + S0) there is
  "no steady-state", "Washout" (1847 to 1852); for Ks much below S0 the population against D "is flat, then drops
  off sharply" (1860 to 1861); productivity peaks at D_opt = mu_max(1 - sqrt(Ks/(Ks + S0))), "Close to washout
  conditions. Operability would be difficult. We would not want to run too close" (1881 to 1888). "Not easy to
  run at steady-state" (1812). The stability test is local [account].
- In the kit: a loop in which the rework made depends on the load: G(L), the rework made at load L (flat while
  checks keep up, steep once they queue and bases go stale, flat again when everything fails), against R(L), the
  rework a check removes (linear up to its capacity). A rule the kit could follow: the curve G is measured
  before a design leans on one operating point, and the point is set back from where the curve turns.
- Law carried: the steady states are the crossings of G and R; a crossing is stable where R rises faster than G
  (the one-variable form of the test [mine]); between two stable crossings lies an unstable one, past which a
  disturbance carries the job to the bad state. The washout law itself has no counterpart (nothing in the kit
  multiplies itself at a bounded rate while being carried off); its shape carries: flat, then a cliff, with the
  best output next to the cliff.
- Condition carried: cannot be known yet whether G bends at all. If the share of places failing does not depend
  on load there is one steady state and the record's 1/(1 - f) is the whole story.
- Size carried: none. To be measured: f against the number of places in work at once.
- Group: 5 (touches 7, the loop).
- Competes with, depends on: S6b-20 (back-off) is how far from the cliff; S6b-22 (the snowball) is the same
  loop's steady-state side.
- Opened: MIT 1540 to 1547, 1604 to 1650, 1700 to 1722, 1794 to 1920.

### S6b-15. A fixed pool saturates; what else binds it enters the law; the slow step and a supply limit read from observed rates
- From: FIELD-CHEMISTRY: A3-048, A3-049 (K14 item 10; MIT lines 253 to 332, 2251 to 2282, 2425 to 2533), A3-051,
  A3-052, A3-053, A3-054 (K14 item 12; MIT lines 2364 to 2394, 2544 to 2602, 2663 to 2767, 2904 to 2917).
- In the field: rate = Vmax S/(Km + S): first order at low load, zero order at high (2687 to 2690), because all
  of the catalyst is bound [account]. For a catalyst that binds several things, r = k[catalyst][A]/(1 + K_A[A] +
  K_B[B] + ...), the denominator "All the things that the catalyst binds to" (2277 to 2280). The slow step sets
  the kinetics; the method is to list the steps, suppose one slow, derive the law, and compare its shape with
  rate data: three suppositions give a straight line, a rise to a plateau, a flat line [account]. At a surface:
  "Slow chemistry limit": the surface sees the bulk and the rate is the chemical one; "Fast chemistry limit":
  the concentration at the surface is near zero and the rate is the transfer's (2380 to 2383). Gas into liquid:
  solubility about 1 mM, a critical level of 0.01 mM (2551 to 2557); growth cannot exceed the transfer
  coefficient times saturation times yield [account]. Inside a particle: when the time to diffuse is long
  against the time to react the inside is starved; the effectiveness factor is the observed rate over the rate
  if the surface level held everywhere [account]. Tests from observed rates alone: no outside limit if (observed
  rate x bed density x radius x order)/(transfer coefficient x bulk level) < 0.15 ("Mears' Test"); no inside
  limit if (observed rate x density x radius^2)/(diffusivity x surface level) is much below 1 ("Weisz-Prater")
  (2904 to 2917).
- In the kit: a pool of fixed size (check slots; requests at once) and what feeds it. Rules it could follow:
  (i) the pool's throughput is read as a saturating curve of offered load, and other work that binds the same
  slots (places in redo, whole checks) is counted in the denominator; (ii) the limiting stage is found by
  supposing each stage slow in turn (hand-out, write, check, landing) and comparing the predicted shape of
  throughput against load with the measured one; (iii) whether supply or the stage itself sets a rate is read
  from the stock at the stage: near empty means the supply sets it and the stage's own speed is hidden; full
  means the stage sets it.
- Law carried: rate_A = Vmax K_A A/(1 + K_A A + K_B B), with Vmax = slots/(time per check); the ceiling of any
  stage = supply rate x yield (the record's R2 and R3 have this form for the meter). The effectiveness factor
  becomes use: observed rate over the rate with every worker fed. No counterpart: the thresholds 0.15 and "much
  below 1" (they belong to diffusion in a particle), the sphere's formula.
- Condition carried: one kind of slot shared by several kinds of work, met. Steady load, broken at a job's
  ends.
- Size carried: none. To be measured: throughput against offered load for the check, with and without redo.
- Group: 5 (points 3 and 9).
- Competes with, depends on: S6b-27 names the limiting stage by use at 100 %; this names it by the curve's
  shape; S6b-21 needs the answer.
- Opened: MIT 2251 to 2282, 2364 to 2394, 2544 to 2560, 2663 to 2700, 2904 to 2917.

### S6b-16. The spread of times through a vessel as a diagnosis of how it is really mixed
- From: FIELD-CHEMISTRY: A3-040, A3-041 (K14 item 6; MIT lines 1293 to 1501).
- In the field: E(t)dt is the "Probability that a fluid element entering the vessel at t=0 exits between time t
  and t+dt"; its mean is the residence time and its variance "measures the broadness of the distribution" (1316
  to 1333). An ideal tube returns a pulse as a pulse, an ideal tank as "a sharp peak with a tail" (1298 to 1302).
  A real tank has "bypassing", "recirculation eddies" and "stagnant volumes" (1303 to 1311); channelling shows
  "peaks for each channel as well as the one for the main portion" (1445 to 1446); bypass adds an early spike and
  dead volume makes the measured mean shorter than volume over flow [account]. Tanks in series: E(t) =
  t^(n-1) e^(-t/ti)/((n-1)! ti^n) with ti the mean over n; variance = mean^2/n, so n = mean^2/variance, both
  measured (1464 to 1487). Limit: "useful for diagnosis, but not for reactor design. To calculate conversion,
  the most straightforward tactic is to model the non-ideal system as compartmental combinations of ideal
  reactors" (1488 to 1490).
- In the kit: the time of every place from its start to its landing, stamped by the dispatcher at no cost. A rule
  the kit could follow: after a round, read the spread of those times for four signatures before any rate is
  believed.
- Law carried: mean time = places in work / places landed per minute. If the measured mean of landed places is
  shorter, part of the stock is not flowing: dead stock = places in work - throughput x mean time [mine, the
  same identity]. An early spike is a bypass (places that landed without passing a stage). A second peak is a
  second route. n = mean^2/variance is the number of stages in series the times behave like: far below the real
  number of stages, one stage holds most of the time or work mixes back (rework).
- Condition carried: steady flow; a round has a start and an end, so the reading is of its middle. Places are
  not alike, so their spread adds to the variance and lowers n; like kinds are read apart.
- Size carried: none in the notes. The limit carries whole: the spread diagnoses the flow and does not give the
  fault rate.
- Group: new: measuring the result (touches 5, point 9).
- Competes with, depends on: S6b-36 (indicators) and S6b-47 (tests by realism) are in the same group; S6b-8's
  dead worker shows here as dead stock.
- Opened: MIT 1293 to 1335, 1440 to 1501.
