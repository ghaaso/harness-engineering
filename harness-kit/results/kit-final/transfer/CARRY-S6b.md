# Carrying S6b: chemistry and chemical engineering, read for how massive parallel work is organised and made accurate (step 3 of the kit's final-design round)

Session S6b (Fable), 10 December 2026, on the brief `research-tree/build/briefs/KIT-FINAL-STEP3-CARRY.md`. His words
(`research-tree/build/KIT-FINAL-DESIGN-STATE.md` lines 7 to 21; `research-tree/build/KIT-REDO-STATE.md`, "His words for
this round") outrank this file.

**Standing. Nothing here was run, built, tried or fetched.** It is a reading and a set of derivations. It designs
nothing and judges no design. Every size given for the kit is a derivation from a field's law and is marked [mine];
none is a result. Figures introduced with "for illustration" use numbers chosen to show a law's shape; none is an
estimate of the kit. No laboratory procedure is written: reagents, conditions and treatment steps in the texts were
passed over, as the accounts had done. The platform's safety check stopped nothing.

**Marks** (those of `TRANSFER.md`): [opened] I opened the plain copy at the lines named, in this session. [account]
taken from an account; I did not open the place. [record] a file of this repository. [mine] my own step, which no text
states. A quotation with a place and no mark is [opened] when its lines stand in the block's "Opened" line, else
[account].

**Counts.** Entries in the group's accounts: 306 (the old account `FIELD-CHEMISTRY.md` by the rows of
`STEP1-MAP.jsonl`, 214: A2-001 to A2-102 and A3-001 to A3-112; `ACC-O1-chemistry.md` 61; `ACC-O6-chemistry.md` 31).
Carried: 242. Not carried: 64 (list (a), part 5). Of the 214 rows of the old account, 30 are its notes of what was not
read and hold no mechanism; they stand in list (a) with what has since been read. All 93 rows that the brief's command
prints as dropped by the record are among the carried except two (A3-045, A3-050).

**How far rule 3 was met.** About 370 K characters of the plain copies were opened by line range, in one pass, for
the old account's laws and sizes and for the new entries marked doubtful or in disagreement. Each block's "Opened"
line names the lines. What was not opened is marked [account] where it is used and is listed in the hand-back.

**Short names of the texts** (all under `C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\chemistry\`,
file `text.squeezed.txt`, unless said): pinch = `c8-dtu-pinch-tech-1`; nptel = `c8-nptel-103107094-lecture2`; biegler =
`c2-biegler-design-slides`; lovei = `lovei-multistep-flow-design`; numbering = `frontiers-numbering-up`; mdpi =
`mdpi-parallel-flow-distribution`; MIT = `c1-mit-10-37-reaction-engineering`; dow = `c5-wsc2016-dow-debottlenecking`;
paper = `c3-skogestad-cce2004-complete-plants`; course 1, 5, 7 = `c3-thailand19-course1`, `-course5`,
`-course7-kaistha`; pfd = `icheme-xviii-23-pfd`; report = `pslg-fuel-storage-lopa`; comah =
`hse-comah-control-systems`; csb = `csb-startup-shutdown`; lore = `icheme-safety-lore-startups`; common3 =
`hse-common3-handover`; page = `hse-shift-handover-page`; copadata = `copadata-batch-control`; catalyst =
`catalyst-deactivation-review`; 11-01, 11-02, 11-03 = the three files of
`research-runs\kit-arch-2026-12-01\F\woolf-control\`.

**The kit's side** is that of `TRANSFER.md` section 2: Q1 to Q14 and R1 to R3. Words used below: a place (one unit
of code to change), a piece (several places in one request), the prefix (the text a request begins with, read from
the cache when another request wrote it), a margin, the spanning piece, a round, the meter, a tier (a model of one
strength), W (requests at once), q (the share of attempts at a place that pass its checks), e0 (the fault share of
raw attempts), m (the share of faults of a kind that one look misses), f (the share of places failing a pass).

**Parts.** 1: this head, S6b-1 to S6b-8 (groups 6 and 1). 2: S6b-9 to S6b-16 (group 7 and the reactor course).
3: S6b-17 to S6b-27 (group 5). 4: S6b-28 to S6b-41 (groups 3 and 8, and two groups named by earlier sessions).
5: S6b-42 to S6b-47 (one new group; measuring) and the five lists.

---

## Group 6. A target computed before any design

### S6b-1. The least outside supply found by a cascade over levels, before any design exists
- From: FIELD-CHEMISTRY: A2-001, A2-002, A2-007, A2-008, A2-011 (K1 items 1 to 4 and 6; pinch lines 109 to 163, 208 to
  248, 291 to 293, 475 to 477, 826 to 859), A3-071, A3-072 (K1 added, items 4 and 5; nptel lines 206 to 235, 329 to 370).
- In the field: the temperature scale is cut into intervals at every stream's inlet and outlet. Law, as printed:
  the deficit of interval i is D_i = (T_i - T_i+1) x (sum of the cold streams' heat-capacity rates minus the hot
  streams'), "Di < 0 need for cooling, Di > 0 need for heating" (pinch 221 to 228); the balance of a block is
  Q_i,i+1 = Q_i-1,i - D_i, started from Q_0,1 = 0 (229 to 233). A negative running value "would mean that heat is
  moving from a lower temperature to a higher temperature", so "the highest negative value ... must now be added"
  to every value (234 to 241). Three numbers are then read: the least outside heating (the value at the top), the
  least outside cooling (the value at the bottom), and the place where the flow is zero, the pinch (245 to 248).
  Sizes: the worked case needs 14,570 kW of heating and 13,140 kW of cooling with no recovery (111 to 112) and
  1,710 kW and 280 kW at the target, at a least approach of 10 degrees (240 to 249): 88 % and 98 % less [mine].
  Conditions: steady state, constant heat capacities (109 to 110); one conserved quantity that moves one way along
  one scale; every stream's duty known before design [account]. It cannot: design the network ("There is not any
  clear method in designing the HEN and therefore the designer shall try different networks", 475 to 476); handle
  streams forbidden to exchange (291 to 293). Carried in its own field to other resources by one algorithm: a
  level or quality, a flow, a load, a high-level resource and a low-level one, for heat, mass, water, hydrogen and
  carbon (nptel 329 to 370). Reported savings: fuel "of upto 25%", energy 10 to 35 %, water 25 to 40 %, hydrogen
  up to 20 % (nptel 208 to 212, 231 to 235); their conditions are not given.
- In the kit: a quantity of the kit can be given this target only if it is used up when used and moves one way
  along a scale of quality. Tokens by tier have that form: a stronger tier can do a weaker tier's place and not the
  reverse (assumed, `TRANSFER.md` lines 759 to 760), and a token spent is gone. A rule the kit could follow: before
  a job runs, list per tier the supply of tokens the window gives it and the demand of the places whose least
  passing tier it is, cascade from the strongest tier down, and state the result as the job's floor.
- Law carried [mine]: with tiers k = 1 (strongest) to K, supply S_k and demand D_k in tokens, R_k = R_k-1 + S_k - D_k
  from R_0 = 0. The most negative R_k is the shortfall of strong-tier tokens that no assignment can avoid; after it
  is added to every R_k, the last value is the weak-tier supply no assignment can use, and the tier where the
  value is zero is the pinch. For illustration: supplies (2, 6, 20) M and demands (3, 4, 10) M give R = (-1, 1,
  11); 1 M of the strongest tier is short whatever is done, 12 M of the weakest stays unused, and the pinch lies
  under the strongest tier. No counterpart: the interval's width (every token of a tier counts alike).
- Condition carried. Met: duties can be listed before the round once the cut is made (group 1). Broken for the
  other quantity the record names, text already paid for (`TRANSFER.md` lines 715 to 724): a cached prefix is not
  used up by being read, so no deficit passes downward and there is no pinch; what carries there is only the
  statement of a floor (the union of distinct text, each token fresh once), which is a count and not a cascade.
  Cannot be known yet: whether tiers have separate supplies. If the plan meters every model on one meter by
  weights (Q3), there is one supply and no pinch between tiers: the floor is then each place done by the tier
  whose weighted tokens per landed place are least. That a stronger tier passes every place a weaker one passes is
  assumed.
- Size carried: the field's 88 % and 98 % belong to its five streams. For the kit: D_k needs the pass share per tier
  and kind of place (Q8) and tokens per place (Q7); S_k needs Q2 and Q3. None is measured.
- Group: 6.
- Competes with, depends on: depends on group 1's cut (duties known first) and on Q3; S6b-2, S6b-3 and S6b-4 rest
  on it. Competes with a routing rule fixed by kind of job (CLAUDE.md rule 5) for the same place.
- Opened: pinch 105 to 165, 205 to 320; nptel 204 to 258, 319 to 372.

### S6b-2. What follows from the pinch: no transfer across it, two systems designed apart from the pinch outward, and where a change or a converter helps
- From: FIELD-CHEMISTRY: A2-003, A2-004, A2-009 (K1 items 1 and 5; pinch lines 273 to 289, 468 to 496, 716 to 825).
- In the field: three rules: no outside cooler above the pinch, no outside heater below it, and no exchanger across
  it "because otherwise all heat flows must be increased with this heat transferred" (273 to 278); breaking one
  "results in higher energy requirements than the minimum" (279 to 280). "The pinch point divides the process
  into two separate systems" that are "designed separately" (281 to 283). The design begins at the pinch, "the
  most constrained part of the problem", and continues outward (468 to 469, 478 to 479); next to the pinch a
  match must obey an inequality on heat-capacity rates (286 to 289; the signs are lost in the copy; hot not above
  cold just above the pinch and the reverse below [account]) and a stream is split when the count of streams or
  the inequality cannot be met (483 to 496). A heat engine is rightly placed wholly above or wholly below the
  pinch and never across it (742 to 755); a heat pump only across it: on one side it lowers a demand by W "in
  expense of an equal input power" (784 to 800). The plus-minus principle: the hot utility target falls with any
  increase in hot-stream duty or decrease in cold-stream duty above the pinch; shifting a hot stream from below to
  above the pinch, or a cold one from above to below, lowers it (812 to 823).
- In the kit, where S6b-1's pinch exists, rules the kit could follow: (i) no strong-tier token goes to a place
  below the pinch tier; (ii) the assignment is made in two parts, above and below, starting with the places at
  the pinch tier; (iii) a change to a place lowers the job's floor only on the right side: making a place
  passable by a weaker tier (a smaller piece, a fuller margin, a check that selects) lowers the strong-tier
  shortfall only if the place sits above the pinch; (iv) a converter that turns weak-tier work into strong-tier
  quality at a cost of extra work (several weak attempts and a selecting check, group 4) lowers the shortfall only
  when it draws from the surplus side and delivers on the short side.
- Law carried: each token moved across the pinch raises the shortfall above and the surplus below by one token
  (the field's "all heat flows must be increased with this heat"). A converter wholly on one side gives back at
  most the work put into it. No counterpart: the inequality on capacity rates next to the pinch (it comes from
  temperature differences along an exchanger).
- Condition carried: those of S6b-1; with one weighted meter none of this holds, because there is no pinch.
- Size carried: one for one, as the law says. Where the pinch lies cannot be computed before Q3 and Q8.
- Group: 6 (touches 4: excess as a converter).
- Competes with, depends on: depends on S6b-1. Rule (iv) bounds group 4's use of weak-tier variants where tiers
  have separate supplies.
- Opened: pinch 205 to 320, 466 to 500, 714 to 830.

### S6b-3. The least number of matches: parties less one, on each side
- From: FIELD-CHEMISTRY: A2-005 (K1 item 1, the law of the count; pinch lines 596 to 612).
- In the field: "a realistic target for the minimum number of units" is (hot streams + cold streams + utilities - 1),
  taken above and below the pinch separately and added, "(Euler's theory)" (603 to 606). Worked: below the pinch
  2 streams and 1 utility give 2; above, 5 streams and 1 utility give 5 (607 to 610). The copy is not consistent
  with itself here: it names a heater below and a cooler above the pinch, against its own rules at 273 to 276, and
  line 611 gives "cooling (1710 kW) and heating (280 kW)", the reverse of lines 246 to 247.
- In the kit: a match is a route, one tier serving one kind of place. A rule the kit could follow: a routing table
  needs no more routes than (tiers + kinds of place - 1) on each side of the pinch to reach S6b-1's floor.
- Law carried [mine]: it is the property of a least-cost transport plan that at most (sources + sinks - 1) routes
  carry anything. With T tiers and K kinds of place on one side, at most T - 1 kinds are split between two tiers;
  every other kind has one tier. For illustration, 3 tiers and 8 kinds: at most 10 routes, at most 2 kinds split.
- Condition carried: S6b-1's. With one weighted meter there is one supply and no kind need be split, except one
  at the budget's edge.
- Size carried: as computed; the field's 2 and 5 are its case's.
- Group: 6.
- Competes with, depends on: depends on S6b-1.
- Opened: pinch 594 to 630.

### S6b-4. One free parameter, the least approach, as a trade with an optimum between
- From: FIELD-CHEMISTRY: A2-006 (K1 item 2; pinch lines 294 to 316, 647 to 657).
- In the field: the driving force sets the equipment: "Q = UA(delta T)", so "a heat exchanger with [an approach
  of] 10 C is about 90% smaller than" one at 1 C (295 to 299); a larger approach raises the cost of outside energy
  and lowers capital, and "a balance between capital cost (heat transfer area) and energy cost ... decides the
  optimum" (299 to 302). Capital "may have the form of a x Area^b + c", energy cost is about linear in the two
  outside duties (303 to 305). An increase of the approach changes the differences most "close to the pinch point"
  and marginally away from it (313 to 316). Typical values: 3 to 5 C for low-temperature processes, 10 to 20 C
  chemical and petrochemical, 20 to 40 C refining, large where exchangers foul and small where refrigeration power
  is dear (647 to 657).
- In the kit: the counterpart is the margin by which the tier given to a place exceeds the least tier that passes
  it, set as a floor q_min on the pass share at which a tier is given a kind of place. A rule the kit could
  follow: one setting q_min per job, chosen where the strong-tier tokens it costs equal the attempts and checks it
  saves.
- Law carried [mine]: attempts per landed place are 1/q, as area is 1/(approach): a tier used at q = 0.1 needs
  ten times the attempts of one at q = 1. A higher q_min moves places to stronger tiers (more strong tokens,
  fewer attempts, a check that carries 1/(1 - f) less). No counterpart: two currencies. In the kit both sides
  are tokens and time, so the trade is between tokens and elapsed time, not between capital and running cost.
- Condition carried: the trade is steepest for the places at the pinch tier, as in the field; elsewhere the
  setting matters little. Not known: q per tier and kind of place (Q8).
- Size carried: the field's values by sector are its own. For the kit nothing can be computed before Q8 and Q13.
- Group: 6 (touches 4 and 7).
- Competes with, depends on: competes with group 4's rule that sets the number of variants from q (a low q can
  be met by more variants of a weak tier or by a stronger tier); depends on S6b-1.
- Opened: pinch 205 to 320, 645 to 660.

### S6b-5. The order of design from the core outward, targets set ahead of design, and a cheap model before a dear one
- From: FIELD-CHEMISTRY: A2-010 (K1 item 6; pinch lines 623 to 628, 673 to 677), A3-068, A3-069 (K1 added, items 1
  and 2; nptel lines 107 to 114, 243 to 258, 321 to 323), A2-069, A2-070, A2-071, A2-072 (K10; biegler lines 47 to
  62, 74 to 90, 93 to 143, 171 to 173).
- In the field: "The design of a process starts with the reactors (in the 'core' of the onion ...)"; once feeds,
  products and recycles are known the separators are designed, then from the heat those two need the heat
  exchange network, and "The remaining heating and cooling duties are handled by the utility system" (nptel 244
  to 251). The analysis can point back at "appropriate changes in the core process conditions", and "targets for
  energy saving can be set prior to the design" of the network (254 to 258); the "key strategy is to set targets
  prior to design" (322 to 323). Against the traditional order, in which recovery is designed afterwards and
  utilities take the rest, recovery is "considered together with process designing" (pinch 624 to 628), and
  targets are set "ahead of design" (673 to 676). Alternatives are first cut by "insight, heuristics and
  thermodynamics, and it then becomes feasible to address the remaining problem ... with optimization" (nptel 111
  to 114). A flowsheet is evaluated first with "shortcut models and linear mass balances ==> flowsheet
  interactions", then with detailed simulation "==> what additional information is gained" (biegler 54 to 57).
  Sizes: design by optimisation takes "1 hr vs. up to 2 weeks of case studies to get same design" (80 to 81);
  simulation gained "4-6 orders of magnitude speedup in 20 years", "About three orders of magnitude due to
  solution algorithms" (74 to 76). "Lower level decisions ... handled by optimizer", higher ones by the engineer,
  "but can easily be misused" (88 to 90). The best heat-integrated flowsheet "Cannot be obtained with insights
  and graphical methods" (173). Three sub-problems each have a picture that shows its trade (biegler 93 to 131)
  [account]. The book behind the deck was not had.
- In the kit, as rules it could follow: (i) the order of `TRANSFER.md` group 6, point 3: how one place is written
  (the unit and its request), then what separates right from wrong (the checks), then recovery (the shared
  prefix), then outside supply (fresh tokens, the meter); (ii) the floors of the outer layers (S6b-1; the union
  of text) are stated before the inner layers are fixed, and an outer layer may send a change back to the core;
  (iii) a design is first run through a balance on paper (R1 to R3 with the job's counts), and a real run is
  made only for what the balance cannot say, the test of a run being "what additional information is gained".
- Law carried: none numeric; an order and a two-stage evaluation. No counterpart: the pictures of the three
  sub-problems.
- Condition carried: the order holds where the inner layer fixes the duties of the outer one. Met: the form of a
  request fixes what a check sees and what text can be shared. The lecture and the deck name methods and derive
  none.
- Size carried: the field's 1 hour against up to 2 weeks is for its tools. In the kit a balance on paper costs
  no tokens and a real run costs a job's tokens (Q7, not known).
- Group: 6 (touches new: how the kit's sizes are computed).
- Competes with, depends on: S6b-35 (a coarse screen before an exact method) is the same two-stage form for
  another place; competes with tuning by repeated runs.
- Opened: nptel 85 to 114, 204 to 258, 319 to 372; pinch 594 to 630, 670 to 680; biegler 45 to 95, 130 to 145, 168 to
  175.

### S6b-6. Steps run with nothing isolated between them are one design: joined they do better or worse than apart
- From: FIELD-CHEMISTRY: A2-062, A2-063, A2-064, A2-065, A2-066, A2-067, A2-068 (K9; lovei lines 63 to 71, 115 to
  141), A3-070 (K1 added, item 3; nptel lines 85 to 105).
- In the field: "As the intermediates are not purified and isolated at the end of each step, all reaction steps
  have to be designed to be compatible with the whole sequence" (lovei 117 to 119). One medium for every step is
  sought first; the last step "specifically required" one, which "motivated us to switch the solvent of [an
  earlier] step in order to simplify the whole sequence" (68 to 71). What an earlier step leaves in the stream is
  taken out before the step it would disturb, by "a buffer vessel"; others "tended to avoid the problem" by
  putting that step last (137 to 141). Joined can be better: intermediates that decomposed during purification
  were passed straight on and "the outcome of the multistep system was better than the overall yield of the
  single steps" (120 to 124). Joined can be worse: fed from the previous step's stream a step gave "poorer
  results ... compared to the same reaction conducted as an isolated step", because something that happened "in
  the storage flask in the single step procedure" no longer happened; an element was added, which "increased the
  number of steps (which contributes to complexity adversely), [but] was advantageous in context of the whole
  process" (126 to 134). Steps are optimised apart first and then connected (137). Transient solids "cannot be
  explored beforehand"; the system is "carefully monitored" (65 to 68). Size: three steps; no rates. The trend to
  let several phenomena take place "within the same piece of equipment" has given savings in investment and
  operating cost, "based on trial and error" so far (nptel 95 to 102). Hold points as practised at production
  scale are not in the text.
- In the kit: a line of requests with no check and no stored state between them (a chain in one hand; several
  steps inside one worker) is one design. Rules it could follow: (i) one form for what passes along the line (the
  proposal's format, the record's schema), fixed by the step that is hardest to please, earlier steps changed to
  it; (ii) what an earlier step leaves that would disturb a later one (the writer's reasoning, tool output,
  half-made edits) is taken out between them by a program, or the disturbing step is put last; (iii) when a wait
  is removed, what used to happen during the wait is listed and an element is added for it (`TRANSFER.md` group 6,
  point 4); (iv) steps are tuned apart first, and the joins are what is then debugged.
- Law carried: none numeric. The field's two directions carry as predictions: joining gains where something
  decays while it waits (a cached prefix past its lapse, a base that moves); joining loses where the wait did work.
- Condition carried: met wherever requests are chained without a check between. Not known: which waits of a
  long session did work that a one-request worker loses.
- Size carried: none in the field. To be measured: faults per place for a joined line against the same steps
  with a check between (the record's measurement 13).
- Group: 6 (point 4); touches 8.
- Competes with, depends on: competes with group 3's rule that every step has its own look (a look between two
  steps is an isolation); S6b-45 (interstage removal) is the same device in another text.
- Opened: lovei 60 to 71, 115 to 141; nptel 85 to 114.

## Group 1. Width from independence that is made before the work starts

### S6b-7. Numbering up: many identical channels, equal treatment put into the shape of the distributor
- From: FIELD-CHEMISTRY: A2-012, A2-013, A2-014, A2-015, A2-016, A2-017 (K2; numbering lines 44 to 45, 62 to 69, 92 to
  100, 125 to 132, 142 to 146, 190 to 207, 234 to 256, 276 to 291, 348 to 366), A3-001, A3-002 (K2 added, items 1 and
  2; mdpi lines 38 to 43, 163 to 186).
- In the field: throughput is raised "by parallelizing microreactors and/or microchannels", a method that
  "ensures that research results carried out in a single microchannel can be directly applied to the design" of
  the plant (numbering 44 to 45, 62 to 64). Law: "The flow equipartition ... is required in order to get the same
  residence time, which results in the same conversion and selectivity" (94 to 97); the uniformity "depends
  largely on the shape of manifolds" (97 to 100). The distribution is computed from a network: each channel one
  compartment, each manifold cut into as many compartments as there are channels, pressure and mass balances
  around each loop; it holds "under laminar flow conditions where the relationship between pressure drop and the
  flow rate in each channel is linear, and the additional pressure drops at entrance, exit, corner, branching,
  and merging of channels are negligible" (197 to 207). "Control by design": flow, temperature and reaction time
  are "implicitly controlled by the shape", which "makes it possible to achieve given operating conditions
  without incorporating a large number of sensors and actuators" (282 to 291). Sizes: twenty channels with a
  trapezium manifold reach equal flow (279 to 281); a channel that widens along its length gives by-product
  yields of 12 % and 16 % against 14 % and 20 % and 6 % more productivity (249 to 255). The thermal and the flow
  design separate only "if reaction progress can be neglected in the inlet and outlet manifolds" (143 to 146).
  The simple model misses "shortcut flow observed at the corners" (348 to 352). A simple model is used first
  because the rigorous one finds its gradient "by repeating CFD simulations while perturbing each design
  variable" (64 to 67). A sensor and an actuator on every reactor "leads to a complicated system which would
  cause various problems during operation" (mdpi 38 to 41) and is "not realistic in terms of cost and
  maintenance" (176 to 180). Three distributors: bifurcation, only for 2 to the n reactors; manifold, any number,
  a blocked reactor found only with a sensor at each; split-and-recombine, a blocked one found "by using two
  sensors" (166 to 186; the lines are doubled in the copy).
- In the kit: N one-request workers on one prefix are the channels; the dispatcher and the prefix are the
  distributor. A rule the kit could follow: equal treatment is built into the form of the request (a
  byte-identical prefix, one model and setting per kind of place, pieces cut to equal size, one check), not
  watched and corrected worker by worker; then what is measured on one request holds for N at once.
- Law carried: in the regime where one request's outcome does not depend on how many run (the field's linear
  regime), q and tokens per place measured at W = 1 hold at W = N. Unequal pieces are channels of unequal
  resistance: they see unequal "residence time" and give unequal conversion; the cut into equal pieces (group 1)
  is the manifold's shape. No counterpart: the resistance network itself.
- Condition carried. Broken: identical channels; places differ, only the form of the request is alike. Cannot be
  known yet: where the linear regime ends on the platform, that is, whether a request's service depends on W (a
  prefix written by one request and not yet readable by the next, Q5; a count limit, Q1): these are the field's
  entrance and branching losses, taken as negligible there.
- Size carried: the field's spread across five reactors is under 2 % for the distributor alone and under 5 %
  running (S6b-8). For the kit: q and tokens per request at W = 1 and at W = N, their difference being the
  non-uniformity. Not measured.
- Group: 1 (touches 5).
- Competes with, depends on: competes with a monitor and a correcting rule on each worker (group 5's loops);
  depends on Q5.
- Opened: numbering 40 to 48, 60 to 70, 90 to 100, 125 to 132, 140 to 146, 190 to 207, 232 to 256, 274 to 291, 346 to
  366; mdpi 36 to 44, 163 to 206.

### S6b-8. The faulty one among many alike, named from two shared measures chosen so that each fault moves them in its own direction
- From: FIELD-CHEMISTRY: A3-003, A3-004, A3-005, A3-006 (K2 added, items 3 to 6; mdpi lines 187 to 206, 255 to 340,
  405 to 461).
- In the field: when one reactor blocks, "the flow and pressure distributions inside the [distributor] change",
  and the deviation at the two measuring points "is different according to the blocked reactor" (mdpi 190 to
  194); "if the distance between two lines in the pressure change diagram is short, this will lead to
  misdiagnosis" (196 to 199). Law: choose the two sensor places and every channel resistance so that the largest
  cosine between the change vectors of any two reactors is least (255 to 264, 283 to 287), subject to a constant
  feed, equal flow in the normal state within a tolerance, bounds on resistances, pressure drop equal to
  resistance times flow in every compartment, and the balances (266 to 281, 288 to 319). Sizes: five reactors; 27
  channels and 16 joints; 10 closed loops (313 to 314); a blocked reactor at 10,000 times the normal resistance
  (165 MPa against 16.5 kPa per unit of flow, the table read by order, 332 to 340); each vector at least 10 kPa
  and the total drop at most 260 kPa (325 to 327). Measured: flows 1.00, 1.01, 1.00, 1.01, 0.99 (435 to 437), "less
  than 2%" between largest and smallest for the distributor alone (414 to 415), "less than 5%" with the reactors
  running, stable "for over 1 hour" (447 to 450). Each artificially blocked reactor was identified (458). When one
  was blocked, "the flow rate shift becomes large as the [reactor] is closer" to it, and "the yield decreased
  because the reaction time was shortened when the flow rate was increased" (454 to 457). Conditions: linear
  resistances; one blockage at a time (the formulation is for "a single blocked" reactor, 289 to 290);
  resistances made to design, each tube measured first (407 to 409). It names the blocked one; it does not
  restore equal flow.
- In the kit: per-request measures are free: every response carries its own counts (tokens read from the cache,
  written to it, output, time). The limit that two sensors relieve, the cost of a sensor on every unit, has no
  price in the kit. What carries, as rules it could follow: (i) the measures watched per round are chosen so that
  each kind of fault moves them in a distinct direction, and each signature is large against the noise (the
  field's floor of 10 kPa); (ii) when one worker stalls, the load is not spread over the others so as to keep the
  total: in the field the neighbours' flow rose and their yield fell.
- Law carried: the criterion, least of the largest cosine between any two fault signatures. For illustration
  [mine]: with the four counts above, a lapsed prefix moves cache reads down and cache writes up; a stalled
  worker moves time up and output to nothing; a broken check moves the pass share to 0 or 1 with the counts
  unchanged. Two faults at once add their vectors and can be misnamed, as in the field.
- Condition carried: one fault at a time is not guaranteed in the kit. Linear addition of signatures is
  assumed.
- Size carried: none can be computed; the signatures are to be measured with planted faults (the record's
  measurement 10 covers it).
- Group: 1 (touches 5, point 9, and new: measuring the result).
- Competes with, depends on: rule (ii) competes with a dispatcher that holds throughput constant (S6b-21);
  depends on S6b-7.
- Opened: mdpi 163 to 206, 255 to 340, 405 to 461.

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

## A new group. The life of a working part: decline, renewal and replacement

The record has no group for a part of the kit that loses its worth with use. Four parts do [mine]: a worker's
window as it fills (the cost side is measured: Q6, 13 to 39 tokens spent per token taken in; the quality side is
not); a cached prefix (it lapses); a record or memory of a codebase (it goes stale as the code changes); a check
(it goes dead unseen, S6b-29). The texts are about catalysts. Their chemistry is not carried (list (a)); what is
carried is how a declining part is classed, watched, renewed and protected. The record placed the old entry K8 in
group 7, point 6.

### S6b-42. Loss of activity classed by its speed and by whether it can be undone; the speed decides between renewal as routine and long life
- From: FIELD-CHEMISTRY: A2-057, A2-058, A2-059, A2-060 (K8; catalyst lines 26 to 39, 70 to 94, 2378 to 2396, 2441 to
  2444); ACC-O1: O1-1, O1-20, O1-39, O1-40, O1-41, O1-61 (catalyst lines 96 to 125, 746 to 789, 1673 to 1822, 3221 to
  3247).
- In the field: "it is inevitable that all catalysts will decay" (catalyst 32); time scales run from "the order
  of seconds" to "5-10 years" (30 to 31), lifetimes "from 10-6 to 15 years" (1736). "Typically, the loss of
  activity in a well-controlled process occurs slowly. However, process upsets or poorly designed hardware can
  bring about catastrophic failure ... all within a few hours" (34 to 39); an upset can cut a life "by orders of
  magnitude, e.g., from years to hours" (1739 to 1740). By mechanism (Table 16, 1715 to 1722): chemical
  degradation, speed varies, not reversible; fouling, fast, reversible; mechanical, varies, not reversible;
  poisoning, slow, "Usually" reversible; thermal, slow, "Sometimes"; loss as vapour, fast, "Sometimes". The
  conclusions say poisoning and thermal degradation are "generally slow, irreversible" (3227 to 3228): the text
  differs with itself on poisoning. Activity is a product of three factors, the density of active sites, the
  rate per site and the effectiveness factor, and "Loss of catalytic activity may be due to a decrease in any of
  the three" (1693 to 1698); a poisoned share alpha leaves (1 - alpha) of the sites (1700 to 1701). At the end:
  "(1) restore the activity ..., (2) use it for another application, (3) reclaim and recycle the important and/or
  expensive ... components, or (4) discard" (2379 to 2381). "The ability to reactivate a catalyst depends upon
  the reversibility of the deactivation process"; some deposits "cannot be removed without further deactivating
  or destroying the catalyst" (2384 to 2390). Law: "The decision to regenerate/recycle or discard the entire
  catalyst depends largely on the rate of deactivation. If deactivation is very rapid ... repeated or continuous
  regeneration becomes an economic necessity" (2391 to 2393). "an ounce of prevention is worth a pound of cure"
  (1728); "Catalyst deactivation is more easily prevented than cured" (3230). A charge may be tens of millions
  of dollars and has to last "3-5 years" (1729 to 1731). In the table of lives, the one of about a minute goes
  with continuous regeneration and those of years with slow mechanisms [account: Table 17's pairings].
- In the kit: each of the four parts is classed on the two attributes before a rule is written for it. A rule
  the kit could follow, from the field's law: a part whose worth falls fast and can be restored is renewed as a
  matter of routine; a part whose worth falls slowly and cannot be restored is protected, kept long and replaced
  at a threshold; and one upset is guarded against apart from ordinary wear.
- Law carried: the decision by rate and reversibility. A worker's window: fast (Q6) and undone by a fresh start
  from the record: the field's form with a life of a minute and continuous renewal is every request fresh on a
  kept prefix. A lapsed prefix: fast, total, undone by a rewrite at the write's cost. A memory of a codebase:
  slow, undone only by deriving it again. No counterpart as a law: the three factors (a window has no count of
  sites); they stay a likeness and are not carried.
- Condition carried: the rate of decline known per part. Known in cost for a window; in quality for none.
- Size carried: the field's lives and costs are its own. For the kit: a(t), the worth of a worker against the
  fill of its window, to be measured (S6b-43).
- Group: new: the life of a working part (touches 7, points 3 and 6).
- Competes with, depends on: S6b-12 gives the time of renewal; competes with mending a worn part in place
  (S6b-46).
- Opened: catalyst 26 to 39, 1692 to 1741, 2378 to 2396, 3224 to 3247.

### S6b-43. Watching a decline: activity relative to fresh, a compensating setting, a threshold set ahead, and a law of decline that ends above zero
- From: ACC-O1: O1-4, O1-23, O1-54 (catalyst lines 192 to 236, 902 to 939, 2786 to 2844).
- In the field: activity is "Reaction rate at time t relative to that at t = 0"; susceptibility is the negative
  slope of activity against the amount of poison; resistance the "Inverse of the deactivation rate"; tolerance
  the "Activity ... at saturation" (catalyst 209 to 218, the table's rows interleaved). The three shapes of that
  curve assume uniform poisoning and no transport limit, "rarely met"; under a transport limit the curves "mimic
  the patterns ... but do not represent" them (225 to 233): a curve's shape alone does not name the kind. In
  service: "20% of the initial catalyst activity is lost in about 14,000 h (1.6 years); however, the plant will
  not shut down until 50-60% of the initial activity has been lost (around 3-4 years)" (2805 to 2807). The loss
  is met by a setting: to keep the escape of one feed "below a target maximum of 2-5 ppm ... the [feed] ratio
  must be maintained near 0.8; under these conditions NO conversion is about 88%" (2808 to 2810). "extra catalyst
  volume is typically added ... to extend periods between catalyst replacements" (2826 to 2827). The level at
  which to act is set at design, "typically 65-75% of fresh activity" (2852). A law of decline: the simple power
  law, -d(D/D0)/dt = ks (D/D0)^n with n "from 3 to 15", "is, in general, not valid ... because it assumes that
  [the measure] ultimately reaches zero"; its order varies with time and temperature, so data "cannot be
  quantitatively compared"; the general law, -d(D/D0)/dt = ks [D/D0 - Deq/D0]^m with m "either 1 or 2", adds the
  limit and makes the effects of conditions comparable (902 to 921, 939).
- In the kit, as rules it could follow: the worth of a part is read by a program as a ratio to its fresh value
  (right places per token in this window against its first requests; the pass share of a remembered rule against
  when it was new); when a setting is used to hold the output as the part declines, the setting's position is
  what is watched, since the output no longer shows the decline; the level at which the part is renewed is fixed
  before the run; spare capacity bought at the start lengthens the time between renewals; a measured decline is
  fitted with a floor.
- Law carried: -da/dt = k (a - a_floor)^m, m 1 or 2. A fit that lets the worth go to zero gives an order that
  drifts and cannot be set beside another run's.
- Condition carried: a worth that can be read while running: met for cost per place; for right work per token
  only where a check runs. The shape of the curve does not name the cause (S6b-47).
- Size carried: the field acts at 25 to 35 % lost by design and at 50 to 60 % in one plant; its first 20 % went
  in about the first half of the life [mine: 14,000 h of 3 to 4 years]. For the kit: none.
- Group: new: the life of a working part (touches new: measuring the result).
- Competes with, depends on: competes with renewing on a fixed count (every n requests); S6b-25 (a proxy under
  a true measure) is the loop this reading feeds.
- Opened: catalyst 192 to 236, 902 to 939, 2803 to 2812, 2826 to 2827, 2845 to 2879.

### S6b-44. Renewal: three grades with what each gives back, parts in layers renewed all at once or one at a time, and a renewal that itself does harm
- From: ACC-O1: O1-43, O1-49, O1-53, O1-55, O1-56, O1-57, O1-58 (catalyst lines 1902 to 2151, 2487 to 2687, 2704 to
  2785, 2845 to 3039, 3216 to 3220).
- In the field: "Cleaning" removes loose restrictions in place and is routine; "Rejuvenation" is mild, in
  place: "activity is partly recovered, but none is added"; "Regeneration" is off-site and complete, "bringing
  the catalyst to its original state or one of even higher activity"; the last two are done after "50-60% of the
  initial activity ... has been lost" (catalyst 2887 to 2900). Rejuvenation gives "only partial (up to 85%)
  recovery" (3033). A unit has "two to four catalyst layers (three is most common)"; at the minimum design
  activity "the catalyst can either be replaced entirely (simultaneous replacement scheme) or one layer can be
  replaced at a time (sequential replacement scheme), usually beginning at the top"; "The sequential method
  results in increased overall catalyst life (on a per-volume-replaced basis), while annual replacement cost
  would be 60% lower for the simultaneous scheme" (2846 to 2856); the figure sets "Replace One Layer Every
  10,000 hrs" beside "Replace All Layer Every 20,000 hrs" at constant volume (2864 to 2871). Costs: replacement,
  the stop for it (it "varied from 2-7 days"), and the loss from pressure drop (2874 to 2877). Regeneration
  costs "approximately 60%" of new; a charge "can be regenerated from 3 to 7 times" (2995 to 3003). From the
  account: the choice between grades turns on the part's age, whether the unit runs all year, transport and
  the cost of taking the part out; renewals are planned "to coincide with ... outages"; the part is inspected
  before and after and one badly damaged is replaced; a renewal can leave the part worse (the heat that removes
  a deposit also degrades the part; a promoter left behind after repeats); the time between renewals is itself a
  setting to optimise; and one duty can be placed where the input is dirty (a life of 3 to 4 years, with renewal)
  or after cleaning (15 to 20 years, none, at a standing cost of 4 to 6 % of the plant's capacity) [account].
- In the kit: for a worker's window the three grades have counterparts [mine]: dropping spent text in place;
  compaction in place, which gives back part and adds nothing; a fresh start from the record, which gives back
  all at the start's cost. Rules it could follow: renewal at the set level of S6b-43; the grade chosen by what
  it costs, what it gives back and how often it can be repeated; renewals timed with stops that come anyway (a
  round's end); a renewal's own harm counted (what a compaction loses is not seen again).
- Law carried: the choice among grades as a comparison of three numbers per grade. The two schemes carry as
  forms: all at once means fewer stops, one at a time a longer life per part replaced. For a prefix in levels
  the one-at-a-time scheme has no counterpart: a changed level ends every level after it. The two placements
  carry as a rule of position: a dear look placed after the cheap checks sees less and lasts, at the price of
  waiting for them.
- Condition carried: the worth given back by each grade: not known for a window (the field's 85 % against all
  is its own).
- Size carried: the field's 60 % of new, 3 to 7 repeats, 85 %. For the kit the cost of a fresh start is the
  prefix read (Q3) plus the record read; S6b-12's law times it.
- Group: new: the life of a working part (touches 7, point 3).
- Competes with, depends on: competes with every request fresh (no renewal at all, S6b-42's fast case); depends
  on S6b-43.
- Opened: catalyst 2845 to 2879, 2887 to 2902, 2992 to 3039.

### S6b-45. Protection ahead of the part: a cheap stage at the entrance, a barrier by size, stages that stop where the damage would start, and a sacrifice that runs out
- From: ACC-O1: O1-5, O1-44, O1-46 (catalyst lines 225 to 236, 393 to 396, 2153 to 2164, 2243 to 2297).
- In the field: a "guard bed" or a "graded catalyst bed with inexpensive, low-activity [catalyst] at the top
  (bed entrance) and expensive, high-activity catalyst at the bottom" (catalyst 2256 to 2258). It works because
  the poison is taken up at the entrance of a bed and in the outer shell of a particle [account]; a regime can
  be chosen that limits "deposits to the outer shell ... while the main reaction occurs uninterrupted on the
  interior" (2266 to 2268). By process design: a sensitive catalyst is run only "to a moderately high
  conversion", and the rest is done "in a second stage to above 95% conversion" on one "not sensitive to" what
  the first stage makes, in place of "costly ... separation" and recycle (2277 to 2282); or the damaging product
  is held down in each stage "by limiting conversion" with removal between stages [account]. A coating whose
  pores give "access ... of relatively small" molecules "while preventing access of larger molecules" (2287 to
  2290). Traps "act as sacrificial stoichiometric reactants ... they are necessarily temporary agents if the
  poison remains in the feed" (2294 to 2297). Poisoned parts are hard or impossible to restore, so removal from
  the feed comes first [account].
- In the kit, as rules it could follow: (i) stages in order of cost and of what spoils them: programs' checks
  and a weak tier at the entrance take what would waste the strong tier (the record's order of looks); (ii) a
  worker's pass is run only as far as it is efficient (S6b-12), and what is left is finished by a stage that is
  not disturbed by what the first left behind; (iii) a program gives a request the place and its margins and
  keeps the large text out (the record's opening rule, group 9 (a)); (iv) a filter of finite capacity (a list of
  known bad patterns) is counted as temporary while the source goes on.
- Law carried: none numeric. Rule (ii) is S6b-6's interstage removal reached from another text.
- Condition carried: a cheap stage that does take the damage: for a model's window, whether early wrong text
  spoils later work is not measured.
- Size carried: the field's second stage to above 95 %. For the kit: none.
- Group: 3 (point 2, the order of looks); touches 6 (the tiers) and the new group above.
- Competes with, depends on: competes with one strong look over everything; S6b-2 (iv) says when a weak first
  stage lowers the strong tier's shortfall.
- Opened: catalyst 192 to 236, 2256 to 2297.

### S6b-46. The cause before the remedy; a fault covered and not removed comes back
- From: ACC-O1: O1-42, O1-52, O1-60 (catalyst lines 1813 to 1901, 2661 to 2702, 3159 to 3220).
- In the field [account throughout; these lines were not opened]: prevention is matched to the mechanism, each
  cause with the lever that acts on it. In one case studied on catalysts from pilot plants under industrial
  conditions, "contrary to prior hypotheses" neither of the two assumed mechanisms was significant; two others
  were, about equally, and "both ... could be largely reversed" by one treatment, which "recovers ~95% of the
  fresh catalyst activity"; the authors: "the power of careful evaluation of the root causes". A poison treated
  in the usual atmosphere is "rapidly buried" under a new layer and returns to the surface at the next step;
  under another condition it leaves: which happens is a race between two rates. Opened: some deposits "cannot be
  removed without further deactivating or destroying the catalyst" (catalyst 2389 to 2390).
- In the kit: a place or a worker that fails. Rules it could follow: the remedy (a further try, a discard, a
  stronger tier, a change of the place) is chosen from the cause found in the run's own record, not from the
  cause supposed; a mend made in the same window leaves the wrong text in it, to re-enter later requests: that
  is the buried branch, and discard with a fresh start (`TRANSFER.md` group 3, points 3 and 4) the removed one.
- Law carried: the race of two rates decides between removal and burial. In the kit's terms, whether a
  corrected statement or the earlier wrong one governs the next request: not measured.
- Condition carried: evidence from the real run. The field's case needed pilot plants and instruments; the
  kit's counterpart is a log that keeps every request.
- Size carried: none for the kit.
- Group: 3 (points 3 and 4); touches 7, point 6.
- Competes with, depends on: competes with a fixed number of further tries for every failure (`TRANSFER.md`
  section 5, row 4).
- Opened: catalyst 2378 to 2396.

### S6b-47. Tests ranked by realism, size and time: small fast ones rank, the real one sizes, and a short test sees only the start
- From: ACC-O1: O1-9, O1-24, O1-29, O1-32, O1-36, O1-37 (catalyst lines 383 to 406, 940 to 955, 1186 to 1192, 1395 to
  1411, 1557 to 1654).
- In the field: "realistic ... test methods should attempt to model reactor operation as closely as possible.
  In addition, the ideal test would require only a small catalyst sample, a simple, inexpensive apparatus, and a
  few minutes" (catalyst 1615 to 1617). Tests of one particle are quick, but "properties of a single particle
  are rarely representative of those for the bed" (1618 to 1619). The realistic test "requires a large quantity
  (e.g., 50 g) ..., an expensive apparatus, and about 20 h"; a newer one "requires only a 5-g sample and about
  1 h" and gives "comparable results", though "the mechanisms for the two tests are different"; a third takes 10 g
  and 30 minutes (1622 to 1630). The small ones agree with each other and "are especially useful for screening
  ... to determine relative strength" (1633 to 1637). "Nevertheless, the more realistic large-scale tests are
  probably needed for accurately determining design ... rates"; since wear in service starts by one mechanism
  and goes on by another, results are collected "as a function of time in order to define which mechanism ...
  operates at startup as well as in the steady-state process. Because the mechanism may be time dependent,
  rapid, small-scale tests may produce misleading results" (1638 to 1644). For one kind of large reactor no
  small test exists (1645 to 1647). From the account: studies of model systems give mechanisms and "cannot be
  quantitatively extrapolated"; a test at levels outside those of the process brings in another phase and is
  invalid; one probe removes the thing it measures and another is used in its place; a rise in pressure drop is
  the shared sign of three causes; strength alone does not say which mechanism of wear will act [account].
- In the kit: tests of the kit itself. Rules it could follow: small fast tests (a few places, minutes) are used
  to rank variants; the rates a design is sized on (tokens per job, faults per place) are taken only from a
  whole job on a real repository; results are kept against time into the job, since a job's start differs from
  its middle (the record's limit of group 5); a test at unreal conditions (a toy repository, faults planted at
  unreal rates) is not read as a rate; a probe that changes what it measures is not used as a measure.
- Law carried: none numeric. The field's split: agreement among small tests supports order, not size.
- Condition carried: small tests that rank as the real one does: shown in the field for one class of reactor
  at laboratory scale, not in general; for the kit to be shown (list (e), 11).
- Size carried: the field's screen takes a tenth of the material and a twentieth of the time of the realistic
  test. For the kit: none.
- Group: new: measuring the result.
- Competes with, depends on: competes with sizing a design from small trials; S6b-5 (a model on paper before a
  run) and S6b-35 (a screen before the exact method) have the same two-stage form.
- Opened: catalyst 1610 to 1647.

---

## The five lists

### (a) Entries not carried (64), by group, each group with its reason

1. **Notes of what was not read; they hold no mechanism (30).** A2-018 (the second paper on the blocked channel:
   since read, S6b-8); A2-024 (the other lectures: since read as K14, S6b-9 to S6b-16); A2-032 (the optimisation
   sub-step and the case results: since read, S6b-27); A2-041 (the comparison of methods and two texts: since
   read, S6b-28 to S6b-35); A2-051 (a sequencing method for start-up: not found by the fetch); A2-056 (the
   hand-over page and the vendor paper: since read, S6b-38, S6b-41; the literature review: not fetched); A2-061
   (the rest of the catalyst review: since read as ACC-O1); A2-073 (the design textbook: not had); A3-026 (civil
   and firefighting sections of the report: outside the purpose); A3-055 (lectures 23 and 24: not in the file);
   A3-067 (figures and equations of the three control texts: not in the copy); A3-073 (lists and references);
   A3-095 (a product's features; no sizes); A3-096 (a scanned chapter, needs rendering); A3-097 (the founder's
   lecture on a chain built on a support, needs rendering); A3-098, A3-099, A3-100, A3-101, A3-102, A3-103 (texts
   still lost); A3-104, A3-105, A3-106, A3-107, A3-108, A3-109, A3-110, A3-111, A3-112 (sizes still owed for the
   earlier round's F1 to F16: yield arithmetic of linear against convergent plans, stepwise yield on a support,
   library sizes, cycle times, counts of alternatives per design level, the recycle law with purge, the
   snowball's gain as a formula, the count of separation sequences). None of these sizes is in any text opened.
2. **Laws of the old account with no counterpart (2).** A3-045 (feeding at an exponentially rising rate to hold
   a growth rate: it needs a population that multiplies itself); A3-050 (binding times of molecular pairs:
   constants of matter).
3. **The surface chemistry of poisons (6).** O1-2, O1-3, O1-6, O1-7, O1-8, O1-10: how a poison atom blocks and
   alters sites, toxicity by bonding state, adsorption energies and coverages, structures, doses. Constants and
   structures of matter; the kit has no quantity they would size.
4. **The chemistry of deposits (7).** O1-11, O1-12, O1-15, O1-16, O1-17, O1-18, O1-19: forms of carbon and coke,
   their temperatures, which are reversible, yields by pore size. One general caution in them is kept in table (b).
5. **Thermal and solid-state change (9).** O1-21, O1-22, O1-25, O1-26, O1-27, O1-28, O1-30, O1-31, O1-47: growth of
   crystallites, thresholds of mobility, phase changes, loss as vapour, restructuring by adsorbates, and
   prevention by temperature. O1-28's replacement at a fixed interval is held in table (b).
6. **Mechanics of the catalyst body (5).** O1-33, O1-34, O1-35, O1-38, O1-48: stress, fracture, the strength of
   agglomerates, routes to resistance.
7. **The chemistry of regeneration (3).** O1-50, O1-51, O1-59: rates of removal by agent, the shrinking shell,
   redispersion. Treatment steps were passed over by the account and are not written here.
8. **Notes of ACC-O6 that are not entries (2).** O6-8 (it says the old account holds the lines whole), O6-31 (a
   note on a boundary of lines).

### (b) Plain facts and limits that are not mechanisms

| fact | value | place |
|---|---|---|
| least approach by sector | 3 to 5 C low-temperature; 10 to 20 C chemical and petrochemical; 20 to 40 C refining | pinch 647 to 657 [opened] |
| reported savings from the targeting, conditions not given | fuel up to 25 %; energy 10 to 35 %, water 25 to 40 %, hydrogen up to 20 % | nptel 208 to 212, 231 to 235 [opened] |
| design by optimisation against case studies; speed of simulation | 1 hour against up to 2 weeks; 4 to 6 orders of magnitude in 20 years, about 3 from algorithms | biegler 74 to 81 [opened] |
| share of a plant's investment in instruments and control | 30 % | course 1, 96 [opened] |
| incidents at start-up against normal running; share in rare operations (refining) | five times; 50 % | csb 14 to 20 [opened; the digest's citations] |
| integrity levels on demand | level 1: 1 in 10 to 1 in 100; 2: to 1 in 1,000; 3: to 1 in 10,000; 4: to 1 in 100,000 | pfd 154 to 159 [opened; exponent signs lost, read from the factors] |
| integrity levels in continuous use, per hour | level 1: 10^-6 to 10^-5; level 4: 10^-9 to 10^-8 | pfd 166 to 171 [opened; read the same way] |
| the line between rare and frequent demand; shortest feasible test interval | one demand a year; 3 to 6 months | pfd 106 to 109 [opened] |
| the most that may be claimed | 10^-6 on demand, 10^-9 an hour for the best system; ordinary control not better than 10^-5 an hour; a person 0.1 typical, 0.01 best | comah 172 to 178, 286 to 289, 758 to 761 [opened] |
| a person's response by time available | 0.1 at 10 minutes, 0.01 at 40 minutes | report 3529 to 3531 [opened] |
| one, two independent, two not fully independent operators | 1 in 10,000; 1 in 100,000; 6 in 100,000 | report 3552 to 3554 [opened] |
| levels across 300 functions of one platform | none 281; level 1, 18; level 2, 1; levels 3 and 4, 0 | pfd 202 to 212 [opened; columns shifted] |
| functions assessed a day | about 25 by the coarse method, about 5 by the exact one | pfd 616 to 618 [opened] |
| target likelihoods by severity (one company's example) | serious under 3 in a million a year; extensive under 2 in a million | pfd 282 to 291 [opened; row borders as extracted] |
| life of a catalyst | from 10^-6 to 15 years; a charge has to last 3 to 5 years | catalyst 1731, 1736 [opened] |
| decline in one service | 20 % lost in 14,000 h; action at 50 to 60 % lost; design floor 65 to 75 % | catalyst 2805 to 2807, 2852 [opened] |
| renewal | 60 % of the price of new; 3 to 7 times; partial renewal gives back up to 85 % | catalyst 2995 to 3003, 3033 [opened] |
| a replacement | 2 to 7 days; needed within 2 to 3 years | catalyst 2876 to 2877 [opened] |
| replacement at a fixed interval where the loss is steady | every 3 to 12 months | ACC-O1, O1-28 [account] |
| tests of wear | 50 g and 20 h; 5 g and 1 h; 10 g and 30 minutes | catalyst 1622 to 1629 [opened] |
| order of the two laws of decline | 3 to 15 (the law that ends at zero); 1 or 2 (the law with a floor) | catalyst 908, 920 to 921 [opened] |
| the amount of a deposit does not give the loss | "structure and location ... are more important than its quantity"; in one study 90 % of the deposit sat where the damage was not | ACC-O1, O1-11, O1-15 [account] |
| a harmful level can lie under what can be measured | half coverage at 1 to 10 parts in a billion, "the lower limit of our present analytical capability" | ACC-O1, O1-6 [account] |
| the catalyst text differs with itself | poisoning "Usually" reversible (table) and "irreversible" (conclusions) | catalyst 1719, 3227 to 3228 [opened] |
| two cited findings on burn-off differ | rate "strongly dependent on the nature of the coke"; rate "independent of ... coke type" | catalyst 2551 to 2554, 2655 to 2657 [opened] |
| the pinch text differs with itself | heating 1,710 and cooling 280 (lines 246 to 247); the reverse at line 611 | pinch [opened] |
| half-lives and delays in a cell | messenger about 7 minutes; proteins hours to days; synthesis tens of seconds | MIT 2159 to 2171 [opened; table mixed] |

### (c) Statements of `TRANSFER.md` that these accounts contradict or sharpen

| lines of `TRANSFER.md` | the statement | what the accounts and the texts give | block |
|---|---|---|---|
| 715 to 724 | text already paid for has the pinch's structure | sharpened: a cached prefix is not used up when read, so nothing cascades and there is no pinch; only the floor (a count) carries | S6b-1 |
| 725 to 729, 759 to 760 | the cascade over model strength gives the least strong-model tokens | sharpened: it needs a separate supply per tier; on one meter with weights (Q3) there is no pinch and the floor is the least weighted tokens per landed place | S6b-1, S6b-2 |
| 463 to 470 | the number of looks from e0 and one miss share m | sharpened: the field's law is a sum over causes, a layer counted only where it is independent of the cause; one e0 and one m overstate what the looks give | S6b-28 |
| 439 to 441 | a person may be claimed at 1 in 10, at best 1 in 100 | confirmed at the source; added: the claim falls with the time given (0.1 at 10 minutes, 0.01 at 40), and two persons not fully independent gave 6 in 100,000 against 1 in 100,000 | S6b-30 |
| 442 to 446 | failure on demand = rate x interval / 2; tests 2 to 5 times the demand | confirmed at the source; added: the condition (tests more frequent than demands), the rule of thumb of an order of magnitude, and that a guard's worth differs by kind of fault | S6b-29 |
| 620 to 621 | an inner loop at least four times faster (K15) [account] | opened: it is the response period of the outer loop at least four times that of the inner | S6b-17, S6b-25 |
| 625 to 626, 669 to 671 | 136 and 147.3 against 174; about 15 % and 22 % below nominal | opened: the three figures stand on one slide; which structure has which is not legible; the two percentages are arithmetic on them | S6b-21 |
| 630, 655 to 656 | back-off = bias + largest dynamic error | confirmed; added: where only the average matters the back-off is the bias alone | S6b-20 |
| 633 to 634 | a list of what is given up, inputs that may saturate paired with what may be given up | confirmed; in the course's own example four of fifteen combinations are marked not handled (the old account says three) | S6b-24 |
| 780 to 781 | a batch's best time; "there may be no optimum" | confirmed; added: the first-order form and what it gives for three sizes of start-up [mine] | S6b-12 |
| 784 to 785, 803 to 804 | restore, use elsewhere, reclaim or discard, by reversibility (K8) | sharpened: the source's deciding quantity is the rate of decline (fast: renewal as routine); 61 new entries add thresholds, grades, schemes | S6b-42 to S6b-44 |
| 1084 to 1086 | a faulty worker named from a few shared measures in place of a monitor on each | sharpened: per-request measures cost nothing in the kit, so the limit that few sensors relieve does not bind; the criterion for choosing measures carries | S6b-8 |
| 1087 to 1090 | ten smaller passes reach 98 % of any finer cut | confirmed at the source: 0.9275 against 0.950 | S6b-9 |
| 1097 to 1100 | the back-off of the window is the spend rate times the time to stop | sharpened: three levels, each gap its own rate times response, the lower response taken as failed; the alarm level is not the working level | S6b-20 |
| 1105 to 1107 | a first check 15 to 20 minutes into a transfer | confirmed; it is 2 to 3 % of a transfer of about 12 hours; added: the written agreement, and the stop on a missing confirmation | S6b-39 |
| 1110 to 1111 | K10: nothing is carried from the outline alone | changed: the deck's two-stage evaluation and its sizes are carried with the lecture's order of design | S6b-5 |
| 1116 to 1118 | K16: released before use (group 2; group 8) | carried whole into the group S2 named, the job's description kept apart from its running | S6b-41 |
| 849 to 850 | start-ups hold most incidents, "five times more often" | confirmed at the digest; it is a citation of an industry study | S6b-37 |
| 1094 to 1096 | K4: waits written into the control logic are the first class | confirmed; added: guaranteed against theoretical changes, the roll-back, the rule against double counting | S6b-27 |

### (d) New places where two mechanisms compete

| # | the place | one mechanism | the other | what would settle it |
|---|---|---|---|---|
| 1 | how finely a pass is cut | many fresh stages (S6b-9) | few longer runs, each driven to its best time (S6b-12); fewer starts (S6b-37) | the order of the kit's work (the record's measurement 11), what a start weighs (Q3), faults by position in a worker's life |
| 2 | the load in one request | held low, one item fed at a time (S6b-10, faults of higher order) | a collection of places per request (`TRANSFER.md` section 5, row 7) | the two exponents; whether like items in one request spoil each other |
| 3 | conversion per pass | low, for the pool's throughput (S6b-11) | high, to spare a check that saturates (S6b-15) | the check's time and slots against a worker's |
| 4 | when one worker stalls | the others keep their own load and throughput falls (S6b-8) | the total is kept and the others take more (a fixed-rate dispatcher) | where the rate is set (S6b-21); the fall of q with load |
| 5 | the form of the controller | single rules with selectors (S6b-23, S6b-24) | one program deciding all settings together | how many limits move within a job; what a joint failure costs |
| 6 | how a slow true measure acts | through the set point of a fast proxy (S6b-25) | directly on the setting | how closely the proxy follows the measure (Q8, Q10); the ratio of their times |
| 7 | the count of looks | one e0 and one m (the record) | a sum by kind of cause (S6b-28) | miss shares by kind of fault (Q10 by kind) |
| 8 | a second look | the same look again, voted (S6b-31, chance misses) | another kind of look (S6b-31, blind spots) | the same place looked at twice by one model and once by another: which misses repeat |
| 9 | sizing looks over a job | a coarse score for all, the sum for the few (S6b-35) | the sum for every place | the number of places and the spread of the coarse score |
| 10 | which tier does a place | a cascade per job (S6b-1 to S6b-4) | a route fixed by kind of job (CLAUDE.md rule 5) | whether tiers have separate supplies (Q3); q per tier and kind |
| 11 | a worn worker | renewed in place by a grade (S6b-44) | every request fresh (S6b-42) | the worth of a worker against the fill of its window; the start's cost |
| 12 | the first results of a round | an early check before the width is spent (S6b-39) | the whole width at once (group 1) | the delay of the check against the cost of a wrong round |
| 13 | what is fixed in the redo loop | a flow inside the loop (S6b-22) | the fresh feed | whether a job has a rate it has to keep |
| 14 | where a job's plan comes from | a released description per kind of job (S6b-41) | a plan made by a model for each job | how alike jobs of a kind are |

### (e) What would have to be measured, cheapest first

1. From a log that already holds every request (no new run): the time of each place from start to landing, read
   for S6b-16's four signatures; the use of each stage (S6b-27); the per-request counts as signatures of faults
   (S6b-8).
2. The meter's delay and its points per minute at one known load (the record's measurement 6): S6b-20, S6b-17.
3. q and tokens per request for the same places at one request at once and at N at once: S6b-7.
4. Faults per place by position in a worker's life, and after an aborted attempt: S6b-37, S6b-12, S6b-43.
5. Pass share and tokens per place by tier and kind of place, with how each tier weighs (Q3): S6b-1 to S6b-4.
6. Faults per decision against decisions asked in one request (the record's measurement 11): S6b-9, S6b-10.
7. Planted faults by kind for each guard, and how often a guard goes dead unseen: S6b-28, S6b-29; the same place
   looked at twice by one model and once by another: S6b-31.
8. The share of places failing against the number in work at once: S6b-14, S6b-22.
9. The check's throughput against offered load, with and without redo: S6b-15.
10. The pass share at a place's own check against faults found later: S6b-25.
11. The same variants ranked by a small fast test and by a whole job: S6b-47.
