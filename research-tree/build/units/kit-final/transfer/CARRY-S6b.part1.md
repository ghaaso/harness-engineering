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
