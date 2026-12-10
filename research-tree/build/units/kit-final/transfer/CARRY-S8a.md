# CARRY-S8a: the branching of blood vessels and the folding of chromatin, carried into the kit's terms

Session S8a of step 3 of the kit's final-design round (Fable), 10 December 2026, on the brief
`research-tree/build/briefs/KIT-FINAL-STEP3-CARRY.md`. His words (`KIT-FINAL-DESIGN-STATE.md` lines 7 to 21;
`KIT-REDO-STATE.md`, "His words for this round") outrank this file.

**Standing. Nothing here was run, built, simulated, fetched or tried. Nothing is designed, chosen, ranked or judged.**
Every size given for the kit is arithmetic on a field's law with numbers named in the line, and is marked. Where a
line says "for illustration" the numbers were chosen to show a law's shape and are not estimates of the kit.

**Accounts carried** (223 entries): the old account `FIELD-TREE-chromatin.md` by the rows of `STEP1-MAP.jsonl`
(A9-076 to A9-105: 30 rows, four of them notes of what was not read); the new accounts `ACC-P35-vessels.md` (P35-1
to P35-68), `ACC-P36-vessels.md` (P36-1 to P36-76) and `ACC-P18-chromatin.md` (P18-1 to P18-49). Each entry's source
place is in its account; a "From" line gives the entry ids and, where it matters, the place.

**Marks.** [opened] I opened the plain copy at the lines named, in this session. [account] taken from the account
entry; the place was not opened by me. [mine] my own arithmetic or inference, which no text states.

**How the two fields are read.** Blood vessels: a tree that carries one supply from a source to very many small end
units and back. In the kit that is the tree of work: the program or session at the root, the units between, and the
leaf requests that change the code; what flows is places of work and the tokens of text handed down. Chromatin: a
very long thread packed so that any place on it can still be reached. In the kit that is the code and the record,
and what a worker is given to see of them.

**The kit's quantities** are those of `TRANSFER.md` section 2 (Q1 to Q14, R1 to R3). Symbols used below for the kit:
T the places a minute that pass through the tree; N_k the units working at once at level k and t_k the time one of
them holds one place; L the leaf requests under a root, n the children of a unit, N the number of levels; h_k the
tokens of text first given at level k and rho = h_(k+1)/h_k; P the tokens of a shared prefix; r and w the weight on
the plan's meter of a token read from the cache and of one written to it, each against a fresh input token (Q3: not
measured); c a unit's capacity (slots, or tokens a minute allotted to it) and f the flow through it.

**The groups** are the ten of `TRANSFER.md` section 3. Two new ones are named here: *the shape and sizes of a supply
tree* (S8a-3 to S8a-6) and *the read table as a measurement* (S8a-24).

Contents: part 1 the supply tree's levels and sizes, S8a-1 to S8a-6 · part 2 how flow is shared and controlled,
S8a-7 to S8a-13 · part 3 building in excess and removing, S8a-14 to S8a-16, and the fold of chromatin, S8a-17 to
S8a-19 · part 4 chromatin, S8a-20 to S8a-25 · part 5 the five lists (a) to (e).

---

## The branching of blood vessels

### S8a-1. The same flow passes every level: how long a unit may hold an item
- From: `ACC-P35`: P35-6 (lines 695 to 710). `ACC-P36`: P36-1 (lines 22 to 75), P36-7 (lines 212 to 216), P36-12
  (lines 31 to 75), P36-21 (lines 551 to 632), P36-22 (lines 635 to 650).
- In the field: the same output of the heart passes the aorta and the whole bed of capillaries, so the speed at a
  level is the flow over that level's total cross-section. **Law:** continuity, v_k = Q / A_k. Sizes: one vessel's
  cross-section falls by 10^6 from aorta to capillary; there are "about 10^9 capillaries", their total cross-section
  "about 1000 times larger than that of the aorta", the speed "about 1000 times slower", from about 40 cm/s to under
  1 mm/s (P35-6; dog, mesenteric bed) [account]. The textbook table, read by order because its column stands one row
  below its names: aorta 2.5, small arteries 20, arterioles 40, capillaries 2,500, venules 250, small veins 80,
  venae cavae 8 cm2; "33 cm/sec", "0.3 mm/sec" and "1 - 3 sec" beside the letters "RT" (`umd-fisher-lecture6` lines
  61 to 71) [opened; the pairing is mine]. 2,500 over 2.5 is 1,000 and 33 cm/s over 1,000 is 0.33 mm/s [mine]. "An
  artery branches 6 to 8 times, forming arterioles"; these "branch 2 to 5 times to form capillaries"; "About 10
  billion capillaries with a total surface area of 500 - 700 m2" (P36-21) [account]. Each tier has one job: arteries
  carry and store pressure, arterioles are the valves, capillaries are "the site of gas, solute, and fluid
  exchange", veins return and store volume (P36-1, P36-12); "The slow flow rate enables time for the exchange"
  (P36-7). Flow in one capillary is intermittent; "the vastness of the capillary bed allows for key averages to be
  considered" (P36-22) [account]. Condition: every unit of flow passes every level; the two counts of capillaries
  (10^9, 10^10) are of different scope and are not reconciled in the accounts.
- In the kit: the levels of the tree of work, from the root through which every place passes to the leaf requests.
  As a rule: the time a unit may hold a place is the number of units working at its level over the tree's rate.
- Law carried: T = N_k / t_k at every level k [mine: Q becomes T; a level's cross-section becomes N_k, the units
  working at once; the speed becomes 1/t_k]. So T is at most the smallest N_k / t_k over the levels, and that level
  sets the rate. Cross-section as a continuous quantity has no counterpart.
- Condition carried: "every place passes every level" holds for work handed down a tree and results handed up; the
  record's group 1, point 3 removes the pass for pieces that do not meet. The field's averaging does not hold: the
  kit's leaves are tens to hundreds, not 10^9, so single leaf times matter.
- Size carried: for illustration, 100 leaves at 30 s a place give T up to 200 places a minute; a single unit above
  them keeps pace only if it holds a place 0.3 s; a unit that is a model turn of 20 s passes 3 places a minute
  whatever the leaves do; a level of such turns keeps pace with those leaves at 200 x 20/60 = 67 units [mine]. The
  time of one request per kind of place is Q13, not measured.
- Group: 5 (touches 1).
- Competes with, depends on: the record's group 5, points 1 to 3 (a program at the centre; the planner as the
  centre that binds; the rate set at the bottleneck) and group 1, point 3; S8a-8 (where the valve sits); S8a-11.
- Opened: `tree\vessels\umd-fisher-lecture6\text.txt` lines 55 to 76.

### S8a-2. Exchange only at invariant end units, each with a bounded reach; a few wide conduits carry over distance
- From: `ACC-P35`: P35-27 (lines 67 to 94), P35-28 (lines 96 to 106), P35-30 (lines 113 to 139), P35-47 (lines 360
  to 390), P35-49 (lines 427 to 439, 492 to 499).
- In the field: oxygen reaches cells only by diffusion over a short distance, so an end unit must lie within that
  distance of every cell. **Law of the reach:** "dt=(2DαP/M0)^1/2", giving "∼20–200 μm" for the values quoted
  (P35-27) [account]. **Law of the carrying cost:** for N parallel tubes "E=QΔP=128μ/(Nπd⁴)·LQ²"; at a fixed total
  volume the pumping power goes "in proportion to 1/d²", so many narrow tubes are a costly way to carry, a few wide
  ones carry over distance, and "a hierarchical structure of branching vessels with widely varying diameters is then
  needed" (P35-28) [account; the 1/d^2 follows from N = 4V/(pi d^2 L): mine]. **Law of cover:** the service volumes
  of each level sum to the whole tissue, "NN vN = NN−1 vN−1 = … = N0 v0" (P35-47). **End units:** the capillary is
  the same in a shrew and a whale and is the only exchange surface, so "B = Ncap Bcap" (P35-49). A mesh gives short,
  even reach and high resistance; a symmetric tree gives low resistance and exchange only in a narrow band; a real
  network needs both, "a vast number of segments (>10⁹)"; the large vessels are "individually preprogrammed", the
  small ones not (P35-30) [account]. Conditions: a one-dimensional analysis for the reach; Poiseuille flow in equal
  tubes for the cost; the cover law "becomes less realistic ... near the heart".
- In the kit: the leaf request as the only unit that changes code, of a size that does not grow with the job (a
  choice the record makes: one request per place); the shared prefix as the wide conduit. As rules: the job's rate
  of landed places is the leaves at once times one leaf's rate; at every level the units together serve the whole
  set of places once.
- Law carried: B = Ncap Bcap carries as it stands. The cover law carries as a partition: N_k s_k = S at every level,
  s_k the places one unit of level k serves and S the job's places. The reach bounds the leaves from below: L is at
  least S over what one request can serve beside its prefix. The square root of the reach law has no counterpart (it
  comes from diffusion against even use). The 1/d^2 law has none either; the kit's own law for the same choice is:
  a text of P tokens carried to n leaves costs n P fresh when each leaf reads it alone and P (w + n r) as one shared
  prefix [mine, from R1].
- Condition carried: the partition is a choice of the kit (the record's group 1). That the leaf stays the same size
  as the job grows is a choice too; where a place does not fit one request it breaks.
- Size carried: for illustration with r = 0.1 and w = 1.25 (not measured) and n = 20, the shared prefix costs
  (1.25 + 2)/20 = 0.16 of the separate reads [mine]. The field's 20 to 200 micrometres and 10^9 units are its own.
- Group: 6 (touches 1).
- Competes with, depends on: the record's group 6, point 1 (a) (the tree of prefixes), group 1 (the cut) and R1;
  S8a-3 (what the levels above the leaf hold); S8a-7 (the leaf level as a mesh with more than one feeder).
- Opened: account only.

### S8a-3. The sum over the levels: what a supply tree holds for each leaf it serves
- From: `ACC-P35`: P35-44 (lines 230 to 256), P35-45 (lines 268 to 321), P35-46 (lines 306 to 358), P35-50 (lines
  448 to 526), P35-51 (lines 542 to 640), P35-52 (lines 642 to 692), P35-53 (lines 694 to 803), P35-54 (lines 817 to
  873), P35-55 (lines 875 to 916), P35-56 (lines 918 to 972), P35-57 (lines 807 to 810, 1085 to 1090), P35-58 (lines
  974 to 1041). `ACC-P36`: P36-72 (lines 89 to 93, 733 to 748, 845 to 877), P36-76 (lines 54 to 68, 767 to 816).
- In the field: the network is taken in levels, n daughters to a vessel, "Nk = n^k", every vessel of a level alike
  (P35-46). Its volume is "the sum of the volumes of the vessels over all the levels"; that sum is written in the
  volume and number of capillaries, and with B proportional to Ncap and mass to blood volume it gives the relation
  of metabolic rate to mass (`savage-deeds-fontana-2008` lines 450 to 502) [opened]. **Law, per level:** with the
  diameter ratio BR^(-1/(2+e)) and the length ratio BR^(-1/(3-g)), the total volume of level i goes as BR^(i x),
  x = (2 - g)/(3 - g) - 2/(2 + e); x below zero means "a decrease in total blood volume of vessels in each level
  from the stem ... to the terminal", x = 0 an unchanged volume per level, x above zero a rising one
  (`huo-kassab-2011` lines 881 to 889, 911 to 912) [opened; equation A 3 itself is an image and absent]. The
  model's two regimes are x = -1/3 (area kept at a branching: e = 0, g = 0) and x = 0 (the cube law: e = 1, g = 0)
  [mine, from the stated ratios]. **Law, whole:** the exact relation "does not predict a pure power law but a
  curvilinear graph"; "the prediction of a 3/4 scaling relationship only holds in the infinite M-limit" (lines 518
  to 520) [opened; equations 5 to 14 are images and absent from the plain copy]. Sizes: fitted exponents below 3/4
  for a network that keeps area at every level, approached fast (an example 0.743); below 1 for one that widens at
  every level, approached slowly, "like ln"; "near 0.81" for the model's mix, with the switch 24 levels above the
  capillaries for n = 2 and 15 for n = 3; humans about 34 levels; 626 mammals show exponents rising toward 3/4 from
  below, the opposite of the mix; "several orders of magnitude in body mass are required to detect curvilinearity";
  29 fits within species average 0.70 over half an order (P35-51 to P35-56) [account]. Measured trees: e = 0.64
  +/- 0.64, g = 0.45 +/- 0.49, x about -0.15; large trees e 0.38 +/- 0.24, small ones 1.07 +/- 0.89 (P36-72;
  lines 876 to 877, 887 opened). The diameter exponent changes along one tree: about -1/2.1 above 200 micrometres,
  -1/1.7 from 70 to 200, toward -1/3 below (lines 742 to 744) [opened]. Conditions: the same n and the same ratios
  at every level is "not exactly true"; n rises toward the capillaries, which lowers the exponent and never to 3/4
  (P35-55); the switch between regimes "will likely take a few levels" and its place is doubted on five grounds
  (P35-54); the data fit a network that never widens, which "would theoretically not be able to 'slow down' blood
  flow": "some modification of assumptions 2–8 is necessary" (P35-58). With organ mass: stem diameter as M^(1/3),
  crown length as M^(7/9) (P36-76).
- In the kit: the text and state held at each level of the tree of work above the leaves (a root prefix, the
  prefixes of areas, a coordinator's window), against the number of leaves. As a rule: what the tree holds per leaf
  is fixed by one number, n rho, the total held at a level over the total held at the level above.
- Law carried: tokens held, each once, H = sum over k of n^k h_k = h_N L sum for j = 0 to N of (n rho)^(-j), with
  L = n^N [mine; the field's BR^x is n rho]. Three cases, the field's three: n rho below 1 (x below zero, the upper
  levels hold most): H grows as L^(1 - x) with the leaf fixed, L^(4/3) at x = -1/3, which is the 3/4 law read from
  the other side; n rho = 1: H = h_N L (N + 1), the leaves' text times the number of levels; n rho above 1: H tends
  to h_N L n rho/(n rho - 1), a fixed factor over the leaves' own text. What one leaf request reads on its way down
  is the path, R = sum of h_k = h_N sum of rho^(-j). On the meter: w H + r L R, beside the leaves' fresh text and
  output [mine]. No counterpart: body mass as proportional to the network's volume; the pulse as the reason for the
  area-keeping regime; the leaf's invariance as a fact (here it is a choice).
- Condition carried: one n and one rho at every level is the kit's to choose; the field does not have it. Whether a
  prefix written at one level is read by all leaves below it is Q5, read and not exercised. The field's warning
  carries whole: jobs span about two orders of size (10 to 1,000 places, one to four levels), so an exponent fitted
  across jobs cannot tell the three cases apart; the field's own remedy is to measure the ratios level by level.
- Size carried: for illustration, n = 8, three levels (512 leaves), 2 K tokens at a leaf: n rho = 1 gives H = 4.1 M;
  n rho = 2 (a parent four times its child) 1.9 M, with a path of 170 K read by every leaf; n rho = 1/2 (a parent
  sixteen times its child) 15 M [mine]. The exponents 3/4 and 0.81 are the field's and are not carried.
- Group: new: the shape and sizes of a supply tree (touches 6).
- Competes with, depends on: the record's group 6, point 1 (a) and group 9 (a) (its "grows as the logarithm" is the
  case rho = 1 of the path: list c); S7's list of summaries per level; S8a-4 (the ratio at one branching); S8a-6.
- Opened: `tree\vessels\savage-deeds-fontana-2008\text.txt` lines 448 to 530; `tree\vessels\huo-kassab-2011\text.txt`
  lines 733 to 748 and 845 to 926.

### S8a-4. A conduit's size as the least sum of two costs; the rule at a branching (Murray's law)
- From: `ACC-P35`: P35-8 (lines 729 to 738), P35-29 (lines 108 to 111, 184 to 185), P35-48 (lines 392 to 425, 1045
  to 1083). `ACC-P36`: P36-54 (lines 44 to 131, 630 to 633).
- In the field: a vessel's radius balances "the power dissipated during Poiseuille flow, and the metabolic cost of
  maintaining a volume of blood. The former is minimized for wide vessels and the latter for narrow vessels".
  **Law:** segment cost "W_j = m_b pi r_j^2 l_j + 8 mu f_j^2 l_j / (pi r_j^4)"; at the least cost the flow goes as
  r^3; with flow kept at a branching, "r_in^gamma = r_out,A^gamma + r_out,B^gamma" with gamma = 3 (P36-54)
  [account]. The same thing said otherwise: wall shear stress, "τw=32μQ/(πD³)", equal throughout the tree (P35-29,
  P35-8). Sizes: gamma 2.33 once pulsing flow, elastic walls and turbulence are counted, 2 where area is kept;
  measured 3.2 in brain, 3.1 and 3.9 +/- 0.12 in retina, "as high as 4" (P36-54); wall shear stress from near 10 Pa
  in mice to under 1 Pa in dogs and humans (P35-8); the departures are "systematic, e.g., arterial shear stress is
  higher than venous ..., and stochastic, e.g., capillary shear stress exhibits a coefficient of variation of >1"
  (P35-29). Two cost laws in one tree: the loss by reflected pulses "can be entirely eliminated" and gives the
  square law in large vessels (radius ratio n^(-1/2) = 0.707); dissipation "can be minimized but never eliminated"
  and gives the cube law in small ones (n^(-1/3) = 0.794); the change "begins at rk≈1 cm and is completed by rk≈1
  mm", and "the ratio of radii in a real system probably changes continuously" (P35-48) [account]. Conditions:
  steady laminar flow; the cost of the branching itself left out; variation of viscosity left out.
- In the kit: the capacity given to one unit of the tree of work. As a rule: a unit's capacity is where a cost that
  falls as capacity grows (places waiting for the unit) meets one that rises with it (what is held ready and unused:
  slots kept, a prefix kept loaded).
- Law carried: in general form, for a cost A f^2 / c^p + B c^q the least is at f^2 = (q B / p A) c^(p+q), so f goes
  as c^((p+q)/2), and where flow is kept at a branching c_in^g = sum of c_out^g with g = (p+q)/2 [mine; p = 4 and
  q = 2 give the field's 3]. The sign of a tree sized so: f / c^g the same at every unit. **The exponents 4 and 2
  have no counterpart**: no entry says how waiting falls or holding rises with a unit's capacity in work done by
  requests. Both are measurements (list e, 5).
- Condition carried: flow kept at a branching holds (places in equal places out). A cost at the branching itself,
  which the field leaves out, exists in the kit (a prefix written, a turn of a unit): broken. If the cost law
  differs between levels (a program at one, a model's turn at another), the rule changes at that level, as the
  field's does at about 1 mm.
- Size carried: none can be computed; p and q have to be measured first.
- Group: new: the shape and sizes of a supply tree.
- Competes with, depends on: S8a-5 (the whole tree moves the exponent); S8a-12 (a local rule that reaches this
  optimum without computing it); the record's group 5, point 5 (variables held constant) and Q13.
- Opened: account only (the law's place in the plain copy was checked through P36-54's equations 9 to 15, opened
  for S8a-5).

### S8a-5. The whole tree's least cost: its size and one ratio move the exponent; the shape holds in a band and flips outside it
- From: `ACC-P36`: P36-55 (lines 191 to 265), P36-56 (lines 303 to 403), P36-57 (lines 147 to 189, 371 to 390),
  P36-58 (lines 414 to 465), P36-59 (lines 467 to 531), P36-60 (lines 533 to 576), P36-61 (lines 11 to 23, 68 to
  78, 578 to 665).
- In the field: with the same flow at every leaf, a segment's flow is its leaves downstream times the leaf's flow,
  "fn = n fleaf"; its radius "rn = rleaf n^(1/γ)" and its length "ln = lleaf (rn/rleaf)^α". **Law:** the power of a
  segment depends only on n: W_n = C n^(1+(alpha-1)/gamma) [Omega n^(3/gamma-1) + n^(1-3/gamma)], the first term
  the keeping of blood and the second the flow's dissipation; Omega = m_b pi^2 r_leaf^6 / (8 mu f_leaf^2), "Both C
  and Ω are defined in terms of the leaf node"; the tree's power is the sum over its segments, with "nin = nout,1 +
  nout,2" at each branching (`keelan-hague-2020` lines 209 to 260) [opened]. Sizes: the single-vessel value 3 is
  recovered at Omega = 1 and alpha = 1; "Deviations from Murray's law are larger for smaller trees"; "For vascular
  tree sizes of between 10^3 and 10^6 segments ... γopt ranges between 2 and 4" (lines 401 to 403) [opened]; the
  fully one-sided tree stays closer to 3 than the fully even one (P36-56). **Three shapes** (lines 414 to 461)
  [opened; the signs "near" are lost in the copy]: gamma near 2 with Omega above 1, or near 4 with Omega below 1:
  "long and narrow leaf nodes originate from the vicinity of the root node", because the term that favours small n
  rules; gamma near 2 with Omega below 1, or near 4 with Omega above 1: "long trunks snaking through leaf node
  sites", because "terms with large n (i.e. thick trunks) are favored"; between 2 and 4 a branching like living
  tissue. The two halves mirror each other under Omega' = 1/Omega, gamma' = 3 gamma/(2 gamma - 3), exactly only at
  alpha = 1. In the band "All morphological properties are insensitive to variation in Omega" and "essentially
  insensitive to changes in N, consistent with additional segments adding more detail, but not qualitatively
  changing the tree structure"; branchings are "moderately symmetric", 0.58 to 0.62; a law of length on radius
  appears by itself, exponent 0.887 +/- 0.088 (P36-59, P36-60) [account]. The search: trees of 100 to 5,000 leaves
  by simulated annealing with two moves (move a node; exchange the parents of two nodes), 10^8 steps; "a 500 node
  tree takes approximately 30 minutes, and a 5000 node tree takes approximately 11 hours on a single thread"
  (P36-57) [account]. Conditions: equal flow at every leaf; two dimensions; no cost at a branching; no pulsing flow;
  the constant m_b not fixed from data. "arterial structure is stable, whereas optimal junction exponents vary"
  (P36-61).
- In the kit: the shape of the tree of work over L leaves. The field's three shapes have plain counterparts: every
  leaf fed straight from the root (a lead with its helpers); one trunk passing each leaf in turn (one long session
  doing the places one after another); a branching of areas. As a rule: which shape costs least follows from how a
  unit's cost changes with the number of leaves below it.
- Law carried: "fn = n fleaf" carries exactly: a unit's load is the leaves below it times one leaf's load. The cost
  law carries in form: a unit's cost is C n^a (Omega n^b + n^(-b)), one part rising and one falling with the leaves
  below it; Omega becomes the ratio, at a leaf, of the cost of holding to the cost of passing. The kit has a term of
  each kind (a window or prefix that must cover more grows with n; a shared prefix's cost per leaf falls with n)
  [mine], but neither exponent nor Omega is known. No counterpart: the exponents 3/gamma - 1, which come from
  Poiseuille flow.
- Condition carried: equal leaves: broken (places differ in size); the paper's own remark is that like segments can
  still be grouped. No cost at a branching: broken. The band's stability is a result of simulation in two
  dimensions on the field's cost; that it holds for another cost law is not shown.
- Size carried: the kit's trees are 10 to 1,000 leaves, the range where the field finds the single-conduit rule of
  S8a-4 least reliable and the whole sum necessary. The search's cost carries as a count: a shape for a tree of 500
  nodes was found in about half an hour of one thread; no entry gives it for other cost laws.
- Group: new: the shape and sizes of a supply tree.
- Competes with, depends on: the record's group 5, point 1 (one dispatcher, no nesting) and group 6 (a tree of
  prefixes): the first is the flat shape for the hand-out, the second a branching for the text (list d, 5); S8a-4;
  S8a-3.
- Opened: `units\kit-final\accounts\plain\keelan-hague-2020.utf8.txt` lines 205 to 262 and 396 to 461.

### S8a-6. Stem and crown: every unit with all below it is one accounting unit
- From: `ACC-P36`: P36-71 (lines 72 to 93), P36-73 (lines 154 to 436, 750 to 768, 823 to 952), P36-74 (lines 103
  to 110, 780 to 781, 954 to 1010), P36-75 (lines 112 to 130, 770 to 789, 1012 to 1066).
- In the field: "A proximal vessel segment is defined as a stem and the tree distal to the stem ... is defined as a
  crown"; "An entire tree consists of many stem-crown units". A stem's own quantities (diameter, flow) are set
  against sums over its crown (volume, length), each divided by the whole tree's value. **Laws**, the model's
  exponent against the anatomical mean (`huo-kassab-2011` Table 3, lines 676 to 722) [opened]: crown volume on stem
  diameter 3 against 3.38 +/- 0.63; stem flow on crown length 1 against 0.94 +/- 0.28; diameter on length 0.43
  against 0.37 +/- 0.08; flow on diameter 2.33 against 2.62 +/- 0.65 (the text's line 787 has 2.64 +/- 0.64, and
  2.32 +/- 0.18 for the large trees); flow on volume 0.78 against 0.79 +/- 0.055. The flow-length law is
  "fundamentally derived from conservation of mass" and is "an expression of balance between supply (perfusion or
  flow) and demand (vascularity)" (lines 780 to 781) [opened]. Sizes: three whole trees of 946,937, 571,383 and
  836,712 segments fit the volume law at 2.96, 3.00 and 2.98; all trees together 2.91, r2 = 0.966, over ten decades;
  trees of four or five orders fit worse (3.90 +/- 0.84; three at 4.45, 5.05, 4.78), where the volume per level
  rises toward the ends (P36-73; lines 752 to 765 opened). Conditions: an even tree; the ratio of flow to length the
  same in every end segment; the capillary net left out "because it is not tree-like"; the equations themselves are
  images and absent, and the exponents are taken from the table and the discussion. Use named by the text: the laws
  "can provide estimates of blood volume and flow rate from medical imaging" (P36-76).
- In the kit: every unit of the tree of work taken with everything below it: its own rate, its own text and its own
  time, against the sums over its crown (tokens held below it, places below it). As a rule: a unit's load is known
  from the size of its crown before the job runs.
- Law carried: the flow-length law carries, being conservation: a unit's flow = K times the sum of the places in
  its crown, K fixed at the leaf. It is exact in the kit only if every place takes the same flow per unit of its
  size (the record's Q7, not measured). The exponents 3, 0.43, 2.33 and 0.78 come from Poiseuille flow with least
  energy and have no counterpart. The way of testing carries: one tree gives as many points as it has units; a fit
  of a unit's own quantity on its crown's sum over all of them shows whether one rule holds at every level.
- Condition carried: the same rule at every level ("self-similarity of form") is not known for a tree of work;
  the field's own small trees break it. The kit's leaf level is a tree where the field's is a net.
- Size carried: a job of 500 units gives 500 points; the field's fits use up to about 10^6. What a fit over one job
  can and cannot show is bounded by S8a-3's condition on small trees.
- Group: new: the shape and sizes of a supply tree (touches 6).
- Competes with, depends on: the record's group 6, point 2 (a target stated per job before it runs) and group 5,
  point 9 (a map of control per kind of job); S8a-3; S8a-5.
- Opened: `tree\vessels\huo-kassab-2011\text.txt` lines 676 to 790 and 845 to 926.

---

## Blood vessels: how the flow is shared and controlled

### S8a-7. Resistances in a tree: a block starves all below it, a wider path takes from its parallels, a loop is the reserve
- From: `ACC-P35`: P35-1 (lines 213 to 251, 273 to 276). `ACC-P36`: P36-2 (lines 83 to 104), P36-32 (lines 1157 to
  1200), P36-63 (lines 104 to 116).
- In the field: a vessel is a resistance, "R=Δp/Q"; "Rseries=R1+R2 and Rparallel=R1R2/(R1+R2)". Raising one
  segment's resistance lowers flow "in all dependent segments of a tree-like structure"; lowering it on one pathway
  raises flow there and lowers it on the parallel ones: flow is "stolen" (P35-1) [account]. Doubling the pressure
  while the resistance doubles leaves the flow as it was (P36-2). The flows of a whole network come from "solving a
  system of linear equations for the pressures at the junction points", repeated because what flows changes the
  resistance (P36-63). The reserve of a tree is a loop: when a vessel is blocked "vascular loops dilate around the
  blockage within minutes", then "Collateral vessels grow size, forming many small channels rather than one large
  vessel"; "Normal blood flow is restored, though maximal blood flow capability may not be attainable" (P36-32)
  [account]. Conditions: steady flow; resistance set by geometry and viscosity only; the view "is simplistic for
  many reasons" and "an essential basis". No size is given for a network.
- In the kit: the units of the tree of work as resistances between a supply (the plan's meter, the slots) and the
  leaves. As rules: a unit that stalls stops every leaf below it; under a fixed total, what one branch gains the
  others lose; a second feeder to the same leaves is what a tree lacks.
- Law carried: under a fixed total F, f_i = F g_i / sum of g, g a branch's readiness to draw (1/R); under a fixed
  head, f_i = P g_i whatever the other branches do [mine: the field's two formulas with the source read both ways].
  Which holds in the kit is R3: where the meter's rate binds the total is fixed and the first form holds. What a
  branch's g is in the kit: its tokens a minute when nothing holds it back; the record gives about 1.1 M a minute
  for a reading session and about 45 K for a one-request worker as it describes one (lines 232 to 235, 316 to 318).
- Condition carried: "dependent segments of a tree": met by any unit through which its crown's work must pass. The
  loop needs a second path that can widen within the time the field names, minutes; in the kit a second path to a
  place is a second prefix or a second parent, whose cost is Q3 and Q4. Not known.
- Size carried: for illustration, two equal branches under a fixed total, one made four times readier: shares 80 %
  and 20 %, the other falling from 50 % [mine]. The field's minutes and "may not be attainable" are its own.
- Group: 2 (touches 5).
- Competes with, depends on: the record's group 2, points 4 and 6 (a second start armed; no stretch without a
  reserve): that reserve is a second start in time, this one a second path in structure; S8a-9; S8a-15 (which of
  two parallel paths is removed).
- Opened: account only.

### S8a-8. The valve sits one tier above the end units, in parallel branches; the fourth power that gives it reach
- From: `ACC-P35`: P35-3 (lines 543 to 628), P35-7 (lines 712 to 727, 1291 to 1294). `ACC-P36`: P36-3 (lines 106 to
  116, 157 to 161), P36-5 (lines 166 to 199, 209 to 210), P36-14 (lines 104 to 165).
- In the field: **Law:** "R=Δp/Q=128Lμ/(πD⁴)"; "a 16% decrease in diameter gives a doubling of flow resistance"
  (P35-3). "About 2/3 of the resistance to flow in the peripheral circulation is in the small arterioles", whose
  diameters change "as much as four times", so "flow can change up to 4^4 = 256 times" (P36-14). Veins at twice the
  diameter have "a 16-fold reduction in flow resistance", so the pressure drop is "in the small arteries and
  arterioles" and "active control of the diameters of these vessels has the potential to modulate blood flow over a
  wide range" (P35-7). "Variation in blood flow to individual tissues/organs is possible because the arterioles are
  arranged in parallel not in series. Total blood flow through all of the arterioles of the body always equals
  cardiac output"; skeletal muscle takes "approximately 20% of the cardiac output" at rest and "as much as 85%" in
  exercise (P36-5) [account]. The price of the fourth power: "precise control of vessel diameters is needed ...
  Lack of such control can lead to maldistribution of blood flow" (P35-3). Conditions: a rigid uniform tube, a
  Newtonian fluid, steady laminar flow; below about 300 micrometres the law departs. Two entries disagree: P36-5 has
  the arterioles' total cross-section as "the smallest"; the table opened for S8a-1 has the aorta smallest at 2.5
  cm2 and the arterioles at 40. Neither is carried as a size.
- In the kit: where the sharing of work between areas is set. As a rule: the valve that shares sits at the level
  where most of a place's waiting is, one tier above the leaves, with the areas side by side under one source.
- Law carried: the rule of place carries with its measure: a level's share of the path's resistance becomes its
  share of a place's waiting, and a valve acts only where the waiting is (the field's two thirds). The parallel
  arrangement carries: the sum over areas equals the total, so one area's share moves without anything changing at
  the root. **The fourth power has no counterpart**: the kit's valve is a count of leaves allowed at once and the
  flow is linear in it. With it go both of its effects, the wide range from a small change and the need for exact
  control.
- Condition carried: areas in parallel under one source: a choice, and the record's group 1 makes it for pieces
  that do not meet. That most waiting lies one tier above the leaves is not known for any job.
- Size carried: the field's range, one branch from a fifth to 85 % of the whole with the total unchanged, is a
  range of sharing and carries as such. Where the kit's waiting lies has to be measured first (list e, 4).
- Group: 5.
- Competes with, depends on: the record's group 5, point 3 (the rate set at the bottleneck, starts pulled by its
  free capacity) places the valve at the bottleneck; this places it by share of waiting (list d, 9); S8a-1; S8a-9.
- Opened: account only.

### S8a-9. The source holds one head; each tissue sets its own flow; the output is the sum of the local flows
- From: `ACC-P35`: P35-2 (lines 253 to 271). `ACC-P36`: P36-4 (lines 118 to 147), P36-6 (lines 176 to 195), P36-13
  (lines 78 to 102), P36-26 (lines 927 to 969), P36-27 (lines 971 to 1038), P36-28 (lines 1044 to 1062), P36-29
  (lines 1064 to 1095).
- In the field: "Blood flow to tissues matches needs of tissues"; "Changes in cardiac output cannot meet the high
  and low demands of blood from a variety of tissues"; "Cardiac output is controlled by the sum of all local tissue
  flows"; "Increased demand causes an increase in output (to a point)"; "Arterial pressure is controlled
  independently of local blood flow control and cardiac output control" (P36-13). **Laws:** "TPR=(MAP−CVP)/CO"
  (P35-2); "CO x TPR = MAP"; "If the flow in is greater than the flow out, blood will collect in the arteries and
  MAP will rise" (P36-4). "Each tissue controls its own blood flow, maintaining the necessary flow but not
  exceeding it", on two time scales, "Seconds to minutes" and "Days, weeks, or months" (P36-26). The local signal
  is the lack of oxygen, by a released substance or directly; the text names both theories and decides neither
  (P36-27). After a cut the flow overshoots, and "Hyperemia lasts in accordance with diminished blood flow - for
  seconds if blood flow has been interrupted for seconds, hours if ... for hours"; muscle flow can rise 20 times
  (P36-28). A rise in pressure raises flow, "but within a minute blood flow returns to normal" (P36-29) [account].
  Conditions: the tissues lie in parallel; the pump is below its limit; one of the two theories of the local hold
  "implies a possible positive feedback loop" and is thought to apply "to a few tissues".
- In the kit: who sets each area's rate. As a rule: the root holds one common quantity steady (a head), each area
  opens and closes its own leaves by its own need against it, and the total is what the areas draw, up to the
  source's limit.
- Law carried: F = sum of f_i; f_i = P / R_i with R_i set inside area i by its own need; the root's one task is to
  hold P as the sum of 1/R_i changes [mine: the field's three formulas with CO as F and MAP as P]. The head has no
  ready counterpart; whatever is held common (a number of starts allowed per free slot, a level of the ready stock)
  would have to act on every area alike and be raised by the root as areas open. The debt rule carries: after a
  cut of length t an area runs above its usual rate for a time that follows t.
- Condition carried: parallel areas: as S8a-8. Below the limit: by R3 the kit's source is at or over its sustained
  rate for the sessions measured, which is the field's "to a point" already passed; there the total is fixed and
  S8a-7's first form holds. A local signal of need: the area's own waiting places (a count a program has).
- Size carried: the field's within a minute, and its 20-fold range for one tissue, are its own. Nothing can be
  computed for the kit before the source's limit in tokens a minute is measured (Q2, Q3).
- Group: 5.
- Competes with, depends on: the record's group 5, point 3 (the rate set at one place, the bottleneck) and point 5
  (variables held constant): here one variable is held and all rates are left local (list d, 2); S8a-10 (what takes
  over at the limit); S8a-12 (a local rule for capacity, not only for opening).
- Opened: account only.

### S8a-10. Loops layered by time, each with its own kind of law: a fast one that resets, a slow one that integrates, and alarms with thresholds
- From: `ACC-P36`: P36-31 (lines 1120 to 1155), P36-33 (lines 1202 to 1289), P36-34 (lines 1290 to 1465), P36-35
  (lines 1468 to 1580), P36-36 (lines 1581 to 1644), P36-37 (lines 1646 to 1826), P36-38 (lines 1829 to 2005),
  P36-39 (lines 2006 to 2097).
- In the field: after a loss, first nervous reflexes, then mechanisms acting "over the course of minutes to hours",
  and "Finally, renal-blood volume control mechanisms dominate" (P36-39). The fast central loop: "Response begins
  within seconds, and pressure can be doubled in 5 to 10 seconds"; a centre holds a tone at all times, so the
  vessels are partly closed at rest and can be moved both ways (P36-34). Its sensor is steep at the normal value and
  "the rate of autonomic reflect is directly related to the rate of change in arterial pressure"; it buffers rises
  and falls alike; "System resets after 1 to 2 days" and "plays no role in the long term maintenance" (P36-35). The
  local loop leaves an error: pressure from 100 to 150 mmHg "causes blood flow to increase 100%, and within 30 to
  180 sec blood flow returns to 15% above normal"; the slow local loop, a change in the number of vessels, "moves
  this 15% elevation back to nearly normal levels within a few weeks" (P36-31). **Law of the slowest loop:** two
  curves, the kidney's output against pressure and the line of intake; "arterial pressure is always returned
  exactly back to the equilibrium point between these two relationships"; "Equilibrium can only be changes by
  shifting one of the two relationships"; a rise in resistance elsewhere raises pressure for a time and leaves the
  equilibrium where it was; the loops of this kind have "an almost infinite gain" (P36-37, P36-39). Alarms: one
  "does not occur until arterial pressure falls below 80 mmHg"; the strongest is "Initiated only when arterial
  pressure falls below 60 mmHg", can raise pressure by 250 mmHg "for up to 10 min", and closes peripheral vessels
  "partially or totally"; neither is "a typical regulator mechanism" (P36-36). When the slow loop's own inflow is
  narrowed, "arterial pressure rises over the course of days to reestablish renal pressure": the level defended is
  the level at the sensor (P36-38). Signals differ by range: carried in the blood to the whole body, to "cells in
  the immediate environment", or to the sender itself (P36-33) [account]. Conditions: slides after a textbook; the
  curves are figures and absent from the plain copy.
- In the kit: the loops that hold the tree of work's rate and its spend on the meter. As rules: loops stand apart
  in time by one to two orders; the fast central loop answers change and lets go; the level is held by the slowest
  loop, which acts until the error is gone; alarms are silent until a threshold well below the normal value.
- Law carried: (1) separation in time: seconds, minutes to hours, days to weeks; the record's group 5 has "at
  least four times faster" from another field. (2) A loop whose answer follows the rate of change and whose sensor
  resets cannot hold a level: the record's group 5, point 8 (a raised setting returns by itself) with its
  consequence. (3) The slowest loop's law carries in form: output rising steeply with the level, intake as a line,
  the level at their crossing; nothing but a shift of one of the two moves it [mine: for the meter, the level
  becomes the window's use, output the rate at which admitted work is stopped or finished, intake the admission of
  new work]. (4) A loop that corrects in proportion leaves a share of the disturbance: the field's 15 of 100. (5)
  The level defended is the one at the sensor: a reading that is late or filtered moves the true level.
- Condition carried: a sensor for the level at the root: the record's section 6, item 6 (how late the meter's
  reading is, and whether a program can read it), not known. The slow loop needs a job long enough for it to act:
  the kit's jobs last minutes to hours, the window five hours and a week.
- Size carried: residue of the fast local loop 15 % of the disturbance after 30 to 180 s; reset of the fast sensor
  1 to 2 days; alarms at 80 % and 60 % of the normal 100 mmHg, the strongest limited to 10 minutes. These are the
  field's proportions; the kit's follow from the meter's own log (the record's group 5, point 4: a rise of 43
  points in ten minutes).
- Group: 5.
- Competes with, depends on: the record's group 5, point 4 (a set point set back from the limit: a fixed set-back,
  where this is an accumulating correction), points 6 and 7 (what is given up in order; stop starting first: the
  field's alarms do the second, at a threshold) and point 8; S8a-9.
- Opened: account only.

### S8a-11. A closed circuit: the pump sends what returns, the stock sits on the return side, a store smooths the pulses
- From: `ACC-P35`: P35-12 (lines 931 to 947), P35-20 (lines 1289 to 1318). `ACC-P36`: P36-9 (lines 256 to 268),
  P36-17 (lines 275 to 318), P36-18 (lines 321 to 437), P36-19 (lines 439 to 504), P36-20 (lines 505 to 548).
- In the field: "the heart can only pump out what enters" (P36-9); "Increase in cardiac output decreases central
  venous pressure"; "Increase in venous flow increases" it (P36-19). "More than 60% of the circulating blood is in
  the veins", which constrict to hold pressure through "up to 20% blood loss"; they are "about 8 times more
  distensible than arteries" (P36-20, P36-17). Valves make the return one-way; standing still the pressure at the
  feet is 90 mmHg, walking 25; where two sets of valves fail a local loop forms, the "private circulation" (P36-20,
  P35-20). **Law of the store:** the large arteries take blood in at each beat and give it out between beats, a
  resistance and a compliance side by side, which gives "the exponential decay of arterial pressure during
  diastole" (P35-12); "Degree of damping is almost directly proportional to the product of resistance and
  compliance" (P36-18); "Vascular Compliance = Increase in Volume / Increase in Pressure"; after a step in volume
  the pressure rises and then "slowly ... is returned to near normal levels" (P36-17) [account]. Conditions: the
  lumped store leaves out waves and their reflection; the curves of the slides are absent.
- In the kit: what goes round is slots, with the places they carry: out to a leaf, back through check and landing,
  free again. As rules: starts a minute equal returns a minute; the stock of places in flight sits where they stay
  longest; a stock next to a source that comes in pulses evens the leaves' supply.
- Law carried: in a closed circuit at rest the flow is the same on both sides, and the share of the whole stock
  found on a side is that side's share of the time round: residence = stock / flow [mine, from continuity]. The
  field puts more than 60 % of its stock on the return side at low pressure, and can press a fifth of the whole out
  of it. The store's law carries only in part: its outflow follows its level, which gives the exponential decay and
  the product of resistance and compliance; the kit's ready stock is drained by free slots, not by its level, so
  the decay law has no counterpart and what is left is that the stock must cover the leaves' rate for the time
  between two pulses [mine].
- Condition carried: a closed circuit: met for slots, not for tokens (tokens are used up). A return that is
  one-way: met where a result, once handed to the check, does not come back to the same leaf (the record's group 7
  sends failures round by another way).
- Size carried: the field's 60 %, 20 % and 8-fold are its own. The share of a place's time spent after its write
  is the record's measurement 15, not measured.
- Group: 5 (touches 7 and 8).
- Competes with, depends on: the record's group 7, points 4 and 5 (the loop's load; one flow in the loop fixed),
  group 5 (the hedging stock, from another field) and group 1 ("limited by the backend"); S8a-1; S8a-9.
- Opened: account only.

### S8a-12. No blueprint: every segment grows or shrinks by one rule on its own signals
- From: `ACC-P35`: P35-25 (lines 1485 to 1507), P35-32 (lines 164 to 176, 327 to 345), P35-33 (lines 182 to 187),
  P35-34 (lines 159 to 160, 187), P35-35 (lines 160 to 161, 188 to 189), P35-41 (lines 291 to 293). `ACC-P36`:
  P36-50 (lines 282 to 323), P36-62 (lines 47 to 132), P36-64 (lines 134 to 147), P36-65 (lines 149 to 158), P36-66
  (lines 160 to 167), P36-68 (lines 219 to 274), P36-69 (lines 276 to 304).
- In the field: with more than 10^9 vessels and changing need, the structure "cannot be predetermined for every
  individual vessel"; it comes from "the more or less autonomous behavior of many individual vessels", against "an
  'engineering' solution ... in which a predetermined and often highly symmetrical structure is designed" (P35-32).
  **Law:** "(1/D_i)(dD_i/dt) = F(S_1,...,S_M)", the same F for every segment; "The outcome is not calibrated
  against a 'blueprint' ... Therefore, the response characteristics must be balanced to guarantee adequate
  structural and functional properties and stability" (P36-62). With shear alone, "F = k(τ − τref)" where "τ =
  32Qη/(πD3)": one segment settles at the target, which is Murray's law (S8a-4) reached without computing it. **Its
  failure:** "two identical segments connected in parallel, and fed by a fixed total flow rate ... if the diameter
  of one segment is increased, it will experience a higher shear stress than the other segment and tend to increase
  further ... the diameter of one segment approaches zero and the other carries the entire flow"
  (`pries-secomb-shear-adaptation` lines 138 to 147) [opened]. **The cure:** "When the diameter of a given segment
  drops to a level at which the flow is inadequate to satisfy metabolic demands ... a growth signal is generated
  which inhibits further decrease", and "inclusion of such a signal can lead to stable network structures including
  multiple parallel pathways" (P36-66). **The full rule** (lines 230 to 252) [opened]: relative growth of diameter
  = k log(shear/reference) divided by a term in wall thickness, + k_md (S_m + k_c S_c), - k_sd; "Sm = log(1 +
  Jm/[Q + QR])", the metabolic signal rising as oxygen falls below a reference; "Sc = Jc/(Jc + J0)", the conducted
  signal (S8a-13); the last term "the tendency for inward remodeling ... in the absence of hemodynamic or metabolic
  stimuli"; a second equation of the same form for the wall's mass. "These steps are iterated until a steady state
  is achieved in which the sum of all positive and negative stimuli for a given segment approaches zero." Seven
  sensitivities; networks of 300 to 1,000 segments, one of 546 (P36-68, P36-69). The pressure signal makes the
  supply side narrow and the return side wide (P35-35, P36-65). A segment's kind is not fixed: "capillaries can
  become conductance vessels" and the reverse (P35-41). The sensitivities cannot be set on one measure: more
  sensitivity to shear evens the shear and saves energy and raises the pressure at the capillaries; reactions
  "cannot be optimized solely with respect to low energy dissipation" (P36-69). The unevenness the rule works
  against is "an inevitable consequence of the geometrical constraints and stochastic mechanisms involved in the
  growth" (P35-25). The preferred level of shear is a set point that a cell's own make-up moves (P36-50)
  [account]. Conditions: vessels "completely plastic", less true of large ones; steady state only; "the model is
  not necessarily complete".
- In the kit: the capacity of each unit of the tree of work (slots, a share of the rate), changed by a rule the unit
  applies to what it sees itself. As a rule: capacity grows where use is above a set point or need below is unmet,
  shrinks where neither holds, and no plan of the tree exists.
- Law carried: (1/c)(dc/dt) = k_u log(u / u_ref) + k_m (S_m + k_c S_c) - k_s [mine: the field's equation 3 with
  diameter as c and shear as u, the unit's use for its capacity; S_m the unmet need of the leaves it feeds; S_c the
  count passed up from below, S8a-13; k_s a standing shrink, which removes a unit that gets no signal]. The failure
  carries with its condition: under a fixed total, two parallel units, the first term alone. If a unit's draw goes
  as c^m and use is counted as f / c^g, then u goes as c^(m - g): unstable above zero. The field has m = 4, g = 3.
  A share of a fixed total in proportion to slots, with use counted per slot, has m = g = 1: the split then drifts
  and nothing brings it back [mine]. No counterpart: the wall's thickness and its equation; the pressure signal.
- Condition carried: a fixed total: met where the meter binds (R3). Complete plasticity: slots can be moved at
  once; a prefix written to the cache cannot (Q4). Steady state: broken; a job starts and ends empty (the record
  says the same of its group 5). Seven sensitivities to balance with no blueprint to check against: the cost the
  record's group 5 quotes from another field for one optimising controller.
- Size carried: none; m, g and the gains are not known for the kit. The field's networks have 300 to 1,000 segments.
- Group: 5.
- Competes with, depends on: the record's group 5 (one dispatcher that recomputes sizes; variables held constant)
  and group 4 (winners expanded; dominance: the same form as the field's failure): list d, 2 and 8; S8a-4; S8a-13;
  S8a-14.
- Opened: `tree\vessels\pries-secomb-shear-adaptation\text.txt` lines 134 to 147 and 219 to 258.

### S8a-13. Need is told upstream and summed at each branching; without it the short path takes the flow
- From: `ACC-P35`: P35-36 (lines 189 to 229), P35-43 (lines 59 to 64, 310 to 325, 342 to 344), P35-65 (lines 553 to
  581). `ACC-P36`: P36-30 (lines 1099 to 1118), P36-67 (lines 169 to 217, 306 to 309).
- In the field: a short path from the supply side to the return side has a steep pressure drop, so high shear, and
  sits in the same oxygen as its feeder; rules on local signals "would therefore favor growth in the short pathway,
  generating a functional arterio-venous (A-V) shunt" at the cost of the long paths (P35-36). Models with only
  local signals "were not capable of predicting observed distributions"; "The additional assumption of upstream and
  downstream information transfer along vessels was needed": downstream by the blood itself, upstream by a signal
  conducted along the wall (P36-67). **Law:** the conducted signal of a segment is that of its downstream end plus
  its own metabolic signal, weakened along its length, "exp(−0.5Ls/L0)" with L0 the length constant; "conduction
  occurs in the upstream direction only at vascular branch points" (`pries-secomb-shear-adaptation` lines 249 to
  250 opened; the legend by the account). Size: "the length constant of the conducted signal should be above 2 mm"
  (P35-36). With conduction cut, "a short proximal arterio-venous shunt ... carries most of the inflow"; further
  out "the arterial vessels nearly disappeared and hypoxia is observed" (P36-67). Local control "can dilate only
  small microvessels"; the vessels upstream widen by another signal, the shear of the raised flow itself (P36-30).
  Where conduction is lost, dense and disordered networks are badly supplied: "high vascularity does not guarantee
  adequate and efficient vascular beds" (P35-43); other models needed "a chemical inhibitor to avoid arteriovenous
  shunts" (P35-65) [account]. Conditions: "Conclusive experimental evidence for this hypothesis has not so far been
  obtained"; the role "was suggested solely based on model simulations".
- In the kit: what a unit between root and leaves knows of the leaves below it. As a rule: each unit receives, from
  below, the count of leaves with unmet need that hang on it, summed at every branching, and keeps its capacity by
  that count as well as by its own use.
- Law carried: S_c(unit) = sum over its children of (S_c(child) + S_m(child)), each weakened by exp(-0.5 l / L0)
  [mine: the field's relation with the sum written out at a branching]. The weakening has no counterpart a program
  must keep: a program passes the exact count (L0 without limit). What carries is the direction and the place of
  the sum: upstream only, added at branchings; downstream the result travels with the work.
- Condition carried: the shunt needs capacity that follows local use (S8a-12) or a keep that goes to the first to
  return (the record's section 5, row 1). Where one program allots all capacity from the whole count, the condition
  is not met and the mechanism has nothing to cure. The field's short path is the kit's cheap, quick place.
- Size carried: none. The field's 2 mm stands against segments of a network of 546.
- Group: 5.
- Competes with, depends on: S8a-12 (it needs this); the record's group 4 (dominance: the first to pass starves the
  rest) and section 5, row 1; group 10, point 2 (talk between running workers does not carry: this signal is a
  count passed by the structure, not a message between workers).
- Opened: `tree\vessels\pries-secomb-shear-adaptation\text.txt` lines 219 to 258.

---

## Blood vessels: building in excess and removing

### S8a-14. Paths are made in excess where need passes a threshold, then each is put to a test of redundancy
- From: `ACC-P35`: P35-31 (lines 141 to 162), P35-37 (lines 154 to 158, 231 to 239, 263 to 264), P35-38 (lines 241
  to 259), P35-39 (lines 191 to 192, 266 to 271), P35-40 (lines 273 to 289), P35-42 (lines 295 to 308). `ACC-P36`:
  P36-11 (lines 77 to 81), P36-40 (lines 79 to 105, 143 to 145).
- In the field: an undersupplied region makes a growth factor; where it "exceeds a threshold" existing vessels put
  out sprouts "at randomly chosen locations, which elongate with randomized directions"; a sprout carries no flow
  and lives on the factor until it meets another vessel (P35-37). The result is a disordered mesh; then "an orderly
  progression of segment diameters along flow pathways" while "redundant segments shrink" and are removed (P35-31).
  "Stochastic angiogenesis inevitably gives rise to some vessels that are redundant", so "overabundant generation
  of new vessels is necessary so that the eventual network has adequate density"; the three processes "occur in
  parallel and not as separate processes" and "cannot be adequately understood if they are considered separately"
  (P35-40). **The test for removal:** "If the shrinking of a given vessel leads neither to local hypoxia nor to
  increased wall shear stress, then it receives no increasing growth stimulus and continues to shrink, eventually
  being pruned. This happens if the local oxygen needs in the vicinity of a given vessel can be met by other nearby
  vessels and if the vessel in question is not the unique flow source to other necessary segments"; for such a
  vessel "a positive feedback loop is set up"; for a needed one either signal gives "the resulting negative
  feedback loop" (`pries-secomb-physiology` lines 266 to 271) [opened]. Sizes, from a simulation in two dimensions:
  at 15 days sprouts, at 25 days most tissue supplied, at 75 days a settled network with the redundant vessels gone,
  its distributions "almost identical" to the observed one (P35-38). After a rise in demand there is "an overshoot
  in vascular density followed by a phase of pruning", and "hysteresis: the increase in vascular density generated
  during a period of higher demand is only partially reversed"; small fluctuations at steady demand "may be
  significant in allowing the network to adjust"; cells turn over in 30 to 300 days (P35-42). Growth is held between
  promoting and opposing factors (P36-11). The first network "contains a large number of redundant and
  nonfunctional vessels"; it is thinned in three ways: segment by segment with the cells kept, a whole bed by
  programmed death, and two vessels fused into one (P36-40) [account]. Conditions: a model's predictions, which
  "merit further experimental investigation"; flow is needed for the removal to run (S8a-15).
- In the kit: paths of work (a unit with its leaves, a prepared start, a second attempt) made in more number than
  will stay. As rules: a path is started where a signal of need passes a threshold; it is removed when the places
  it serves are served by a neighbour and nothing needed is fed through it alone.
- Law carried: the test carries as two conditions a program can decide for a unit u: (i) every place under u has
  another unit that serves it; (ii) no needed unit is fed only through u. Removal is by the standing shrink of
  S8a-12; protection is by the two signals, unmet need and rising use. The field's reason for the excess is that
  placement is random. Where a program names the places from the map (the record's group 2, point 2) that reason
  is absent; where places are found during the work (the record's section 5, row 3) it is present [mine].
- Condition carried: growth, sizing and removal running together: the field says excess with weak removal gives a
  dense, disordered and badly supplied network (S8a-13, P35-43). A signal of need with a threshold: an area's
  waiting places. Flow during removal: a test of this kind cannot run on an idle tree.
- Size carried: settling took three times as long as first cover (75 days against 25) [mine, from the simulation's
  three dates]. The hysteresis has a counterpart with a price: a prefix kept loaded after a burst costs its keeping
  (Q4: it lapses five minutes after its last hit), so in the kit the added capacity reverses by itself unless paid
  for [mine].
- Group: 2.
- Competes with, depends on: the record's group 2 (every place prepared three to five times over; the unused one
  dropped at no cost) and group 4, point 6 (losers kept): list d, 4; S8a-12; S8a-15.
- Opened: `tree\vessels\pries-secomb-physiology\text.txt` lines 262 to 273.

### S8a-15. Which of two neighbours goes: the one whose flow has fallen against the other's; its material moves into the one that stays
- From: `ACC-P35`: P35-59 (lines 101 to 134, 1806 to 1809), P35-60 (lines 136 to 145, 501 to 505), P35-62 (lines 161
  to 180, 499 to 526), P35-64 (lines 182 to 200, 489 to 497, 599 to 610, 628 to 1073). `ACC-P36`: P36-41 (lines 109
  to 118), P36-43 (lines 141 to 196), P36-44 (lines 195 to 196, 389 to 390), P36-45 (lines 198 to 204), P36-46
  (lines 206 to 221), P36-47 (lines 223 to 240), P36-48 (lines 249 to 274), P36-49 (lines 276 to 280), P36-51 (lines
  325 to 334, 367 to 374), P36-52 (lines 336 to 383).
- In the field: removal starts with "a blood flow-driven selection of the regressing vascular branch" (P35-60).
  **Law of selection:** "it is not the magnitude but the gradients of blood flow that rule"; the threshold "seems
  variable and depends on relative levels on juxtaposed vessel segments" (P35-62). Sizes: in two computed events
  the removed vessel stood at 0.55 +/- 0.05 and 0.18 +/- 0.02 where the neighbour that stayed stood at 1 +/- 0.2
  and 1; removed vessels of another tissue at 0 to 1 and about 0 (`capillary-pruning-2020` Table 1, lines 385 to
  419) [opened; the rows opened do not show the unit, which the account gives as dyn/cm2]. **Order in time:** the
  two branches start with equal diameter and unequal flow; "a decrease in blood flow occurred before vessel
  stenosis in the pruned segment"; the difference grows "until there was no blood perfusion" (P36-48); flow
  "decreased irreversibly prior to the onset of regression" (P35-62). **What becomes of the loser:** its cells
  "migrate intraluminally from the regressing segment to the higher-flow adjacent vessel" and join it (P35-60);
  "95% of vessel pruning events in the mouse retina were not related to EC apoptosis but through EC rearrangement"
  (P36-43); death "is not essential to vessel pruning and cannot trigger" it (P36-45). Steps: "initial selection,
  stenosis, retraction and resolution" (P36-43), in one of two orders by whether the branch still carries flow
  (P36-46); the cells turn toward the vessel that stays, and show no direction in the one that goes (P36-49). Where:
  a rung "between two parallel primary vessels (H-type)" or one side of "a small local loop (O-type)"; the longer
  segment tends to go (P36-43, P36-44). Time: about 24 h for a segment; removed segments do not pile up (P35-60);
  events "in hours to a few days" (P35-59). Tests by intervention: flow kept through a segment "prevents" its
  removal; flow slowed everywhere blocks removal, which "recovers ... after drug withdrawal"; lower flow also
  leaves "an oversimplified" network (P36-48). The cells read the course in time and the slope in space of the
  signal, "not only its size" (P35-64). Gates: cover by neighbouring cells closes "a plasticity window", and
  without it there is "excessive vessel pruning" (P36-47); a factor made "at newly formed branch points" whose loss
  gives "excessive vessel pruning" (P36-51); a signal that sets "the sensitivity of ECs to shear stress", whose loss
  removes vessels at low flow (P36-52). A whole passing network goes another way: one death blocks the vessel and
  the standstill kills the rest (P36-41) [account]. Conditions: mouse retina and zebrafish; most values are
  computed, on assumed inlet pressures.
- In the kit: two parallel paths on the same places: two units over one set of leaves, two attempts at one place, a
  second start beside the first. As rules: the one whose use has fallen against its neighbour's is removed; what it
  holds goes to the one that stays; a new path is spared the test for a time.
- Law carried: the choice is by the ratio u_a / u_b of two neighbours, not by a level: remove a when the ratio has
  stayed below a threshold; the fall comes first and the removal follows it [mine: the field's rule with flow as
  use]. The loser's material is moved, not dropped and not kept apart. The two gates carry as settings: a time of
  grace at a new branching; a mark of maturity after which a path is no longer tested.
- Condition carried: flow while the test runs. Two paths side by side on the same leaves: a second start (the
  record's group 2) or variants (group 4) give that. Moving the loser's material breaks a condition of the record's
  groups 3 and 4: variants and looks that have not seen one another (list d, 3).
- Size carried: a ratio of 0.18 to 0.55 at removal, from two events; about a day for a removal; 95 % of removals by
  moving. A threshold for the kit has to be measured: the use of parallel paths before one stalls (list e, 7).
- Group: 4 (touches 2).
- Competes with, depends on: the record's group 4, point 6 (losers kept as spares), group 3, point 4 (discard and
  make again), group 2, point 4 (the lap rule: the first to pass is kept and the other cleared) and section 5, row
  1; S8a-14; S8a-16.
- Opened: `tree\vessels\capillary-pruning-2020\text.txt` lines 340 to 489.

### S8a-16. The busy conduit is doubled in place; two small ones under the highest flow are merged into one
- From: `ACC-P35`: P35-61 (lines 147 to 159), P35-63 (lines 528 to 551), P35-66 (lines 583 to 597, 1818 to 1819).
  `ACC-P36`: P36-42 (lines 120 to 139, 315 to 319).
- In the field: raised flow is "a prerequisite for initiation of capillary splitting aimed to restore blood flow
  and shear stress in the duplicated segments"; it happens only where there is flow (P35-63). Sizes: a sustained
  rise "between 50 and 60%" starts it; in one tissue the value "Prior to splitting" was 11.4 +/- 1.0 where the
  resting value was 5.6 +/- 0.8 (`capillary-pruning-2020` Table 1, lines 375 to 383, 479 to 485) [opened]; the
  first pillar across the vessel in "40 min to few hours", the whole division "in 3 days" (P35-61). It begins at
  spots of low shear inside a vessel of high flow, where the flow has risen sharply after a low: "sharp gradients
  ... promote capillary duplication" (P35-63). The reverse: "two small vessels fuse into one vessel with a larger
  diameter"; this "was restricted to the highest blood flow"; it "automatically select[s] the fused vessel segment
  according to the magnitude of blood flow velocity, which contributes to enlarging the vessel diameter and forming
  a tree-like structure"; the order of sizes stands by embryonic day 9.0 to 9.5, the first mesh at 8.5 (P36-42). Doubling and
  removal are "two different mechanisms ... coordinated in time and space" (P35-66) [account]. Conditions: how the
  raised flow starts the division "is far from being understood"; the two are "still often considered independent".
- In the kit: a unit whose load has risen and stayed up is made two side by side; two small neighbouring units
  where the flow is highest are made one larger. As rules: the trigger is a sustained rise, not a peak; a trunk is
  made by merging where flow is highest.
- Law carried: a unit split in two equal halves carries half the flow in each, so its load for its capacity halves
  [mine]. Read with the field's sizes: started at about twice the resting value in one tissue, the split brings
  each half back to about the resting value, which is what "aimed to restore" says. Merging is the same law run
  backwards at the place of highest flow, and is how a mesh of equals becomes a tree with a trunk.
- Condition carried: a rise that is sustained: the course in time is read (S8a-15, P35-64). Flow present. A unit
  that can be doubled in place: in the kit a second unit on the same prefix (Q5: whether a second request reads a
  prefix the first wrote, not exercised).
- Size carried: a sustained rise of 50 to 60 %; about twice the resting value before the split in one tissue; hours
  to three days. None can be computed for the kit.
- Group: 5 (touches 4).
- Competes with, depends on: the record's section 5, row 8 (the first move under overload: more capacity at the
  loaded stage, or stop starting) and its entry on cutting the slow pieces finer and running them first; S8a-12;
  S8a-15.
- Opened: `tree\vessels\capillary-pruning-2020\text.txt` lines 340 to 489.

---

## The folding of chromatin

### S8a-17. The base fold: contact falls as a power of the distance along the thread, and the power tells how the scales share
- From: `FIELD-TREE-chromatin.md`: A9-084 (CR-E, lines 59 to 64), A9-085 (CR-E, lines 64 to 66), A9-088 (CH1, line
  80). `ACC-P18`: P18-31 (lines 214 to 240), P18-41 (lines 153 to 169).
- In the field: where strands cannot pass through one another, a chain mixes "exceedingly" slowly and stays in "a
  non-equilibrium and long-lived hierarchically organized and unknotted, state", in which "continuous regions of the
  chromosome form compact spatial blobs", "at the scale below ~10 Mb". **Law:** "P(s)~s^−a" for contact and
  "R(s)∼s^v" for distance in space; "Interphase animal chromosomes typically yield a≈1-1.2 and v≈0.25-0.3, for
  s≈0.5-10Mb"; with the loop motor removed "P(s)~s−1.1 scaling from 10 Kb to 10Mb"; a chain free of the constraint
  gives "a≈1.5 and v≈0.5" (`dekker-mirny-2024` lines 342 to 351, 373 to 383) [opened; the decimal points of lines
  349 to 351 are damaged and are read by lines 375 and 379]. Dynamics: "a displacement of ~1 micron during ~24h";
  "about 40 minutes for a chromosomal region of 0.5 Mb to sample its conformations", while a region of about 2 Mb
  "didn't equilibrate in 40 minutes"; the measured exponent of motion, 0.35 to 0.5, is "hard to reconcile" with the
  0.2 to 0.4 this state should give; and "It remains to be seen whether such ... folding and chromosomal territories
  have any specific functional roles or simply represent a memory of the unentangled telophase state" (lines 353 to
  354, 388 to 404) [opened]. From the course notes: "A strong diagonal ... indicates that regions that are close
  together in 1D are also likely to interact in 3D" (P18-31); "the frequency decays with the inverse of the
  distance", put with the question "But is this true?", and a chain that bends freely beyond about 150 base pairs
  (P18-41) [account; the opened text answers the question with a between 1 and 1.2]. The old account's round-2
  figures (one cell in 100 at 100 kb; one in 1,000 to 10,000 at 1 Mb) come from texts that are not in this round's
  folder: looked for, not found, not carried.
- In the kit: how a worker's need for another place falls with the distance between the two along an ordering of the
  code (tokens along the file tree, or steps on the map). As a rule: the need falls as a power of the distance, and
  the power is measured, not assumed.
- Law carried: P(s) = K s^(-a). The share of all needs that falls between s and 2s goes as s^(1-a) [mine]. At a = 1
  every doubling of distance holds an equal share; at a = 1.5 each doubling holds 0.71 of the one before. For a tree
  over the code with fan-out b the share at level k goes as b^(k(1-a)). The field's two values are reference
  points: an order kept from a compact start and never mixed gives a near 1; a free chain gives 1.5.
- Condition carried: strands that cannot pass through each other: no counterpart; code can be moved anywhere, so the
  kit's power is whatever the code's history left. The law's range, below about 10 Mb, is the
  field's. The field's own caution carries: a contact is not a working interaction (S8a-19, S8a-24).
- Size carried: for illustration at b = 8: a = 1.1 gives each level up 0.81 of the level below; a = 1.5 gives 0.35
  [mine]. The power for code is the record's measurement 14 with a fit added (list e, 2).
- Group: 9 (d).
- Competes with, depends on: the record's group 9 (a) (a node opened by its estimated error) and S7-1, which notes
  that no entry gives a power law of need against distance for code: this field has one for its own thread, with
  two reference values; S8a-19; S8a-24.
- Opened: `tree\chromatin\dekker-mirny-2024\text.txt` lines 340 to 406.

### S8a-18. Packing by levels: a first level that takes any content at an even spacing; the middle levels are not fixed structures
- From: `ACC-P18`: P18-17 (lines 291 to 306, 487 to 493, 657 to 658), P18-21 (lines 485 to 520, 541 to 543), P18-22
  (lines 522 to 526, 672 to 673), P18-23 (lines 536 to 547, 599), P18-28 (lines 45 to 88), P18-29 (lines 49 to 55,
  124 to 127, 239 to 240), P18-37 (lines 1 to 5, 47 to 69), P18-48 (lines 264 to 305), P18-49 (lines 307 to 313).
- In the field: 2 m of thread in a nucleus about 6 micrometres across (P18-37); "a length-to-width ratio of more
  than 10 million to 1" (P18-17); "20 km of 20 μm thick thread in something the size of a tennis ball" (P18-28).
  First level: about 146 or 147 base pairs wound 1.65 or 1.67 times round a core of eight proteins, with a linker
  of about 50 base pairs (another text has about 80); the cores "can bind to virtually any sequence" (P18-21,
  P18-28, P18-48). Tails reach from one bead to the next, and marks on them change the fold above (P18-22). Second
  level: a coil of 30 nm seen in extracted material, which has "not yet been confirmed in vivo"; "the intermediate
  structures of DNA are not yet well characterized" (P18-23, P18-28). Above: units of about 1 Mb; each chromosome
  in its own territory, with "far more intra-chromosomal rather than inter-chromosomal interactions" (P18-23,
  P18-29). With the beads taken off, the thread loops out from a scaffold along the axis (P18-49) [account]. No law
  is stated. Conditions: the levels were found in extracted material; two of the texts' summaries are marked on the
  page as written by a language model, and figures from them are marked in the account.
- In the kit: the cutting and packing of the code or the record into what a worker is given. As a rule: the first
  level is a unit that takes any content at an even spacing and leaves a short open stretch between units.
- Law carried: none; the texts state none. What carries with its sizes is the make-up: a first level that is
  regular and blind to content (the record's group 1: "a rule that cuts without reading the content"); a top level
  that is firm (each thread apart from the others); and between them no fixed structure, only the odds of S8a-17,
  S8a-19 and S8a-22.
- Condition carried: a unit that binds anything: a program's cut does. The field's first level leaves the content
  readable only after unwinding; the record's summaries are made to be read as they are: no counterpart there.
- Size carried: of each repeat about three quarters is wound and a quarter open (146 of 196), or about two thirds
  by the other text's linker (147 of 227) [mine].
- Group: 9 (d) (touches 1).
- Competes with, depends on: S7's group on the shape of the tree over the code; S8a-21 (the same thread cut into a
  gapless row of loops); the record's group 1, point 2.
- Opened: account only.

### S8a-19. A border made by contact added inside it, not by a wall
- From: `FIELD-TREE-chromatin.md`: A9-078 (CR-B, lines 38 to 43), A9-090 (CH3, line 82), A9-091 (CH4, line 83).
  `ACC-P18`: P18-2 (lines 77 to 116), P18-4 (lines 136 to 153, 281 to 286), P18-5 (lines 155 to 162), P18-6 (lines
  164 to 172), P18-38 (lines 72 to 89).
- In the field: "By forming ∼100–200 kb loops, extrusion ... increases the contact frequency between all regions on
  the same chromosome", most "for loci separated by <3 Mb"; "Because loops are unlikely to get formed across TAD
  borders (depending on the permeability of CTCF barriers ...), the contact frequency within TADs is increased more
  than between TADs". The raised contact inside a domain "is caused by different positions of individual extruded
  loops in different cells and at different times, rather than caused by a fixed loop between two CTCF borders.
  Simulations show that a fixed loop does not increase contact frequency within a loop interior, nor insulates"
  (`mirny-dekker-2021` lines 206 to 216) [opened]. Sizes: "around 2–4-fold" more contact inside than between
  neighbouring domains (P18-2) [account]; the old account has two to three times from the 2021 text, a phrase
  looked for at the lines opened and not found there. The two ends of a "loop" seen in the map are "in detectable
  proximity (<200–300 nm) in merely 10% of cells" (line 173) [opened]; two barrier sites 0.5 Mb apart "form a
  stable interaction only about once per day" (`dekker-mirny-2024` line 402) [opened]. In single cells there are
  "widespread 'violations'" of the borders, which are the base contacts that the motor "does little to prevent"
  (P18-4). Barriers stop a motor coming from one side only, and let some through; that alone gives stripes, corner
  peaks and "the often-noted nested appearance ... without hierarchical spatial folding" (P18-5). What does not
  make a domain, each with its counterexample: attraction between kinds (it must also give a pattern far from the
  diagonal); a bond between the two border sites (a stable loop, no gain inside); borders that are stiffer or
  thicker (no insulation beyond their own size) (P18-6). Domains and the groups by kind "span comparable length
  scales, overlap, and coexist" (P18-2); they line up with one-dimensional marks (P18-38) [account]. The old
  account's round-2 figures for A9-090 and A9-091 (75.9 % of borders kept between two species; 2 or 370 genes
  changed on sudden loss; a loop cutting outside contact by about 30 %) were not opened and are not carried.
- In the kit: the border of a box, as it shows in what workers read. As a rule: a border is the edge of where a walk
  that assembles a worker's view adds reads; reads across it are fewer, not none.
- Law carried: reads(i, j) = base(s) + added(i, j), where the added part crosses a barrier only by the barrier's
  leak q; inside over across = (base + added) / (base + q added) [mine: the field's account written as a sum]. The
  record's 9 (d) has the border as odds and the ratio as a thing to measure; this gives how such a border is made,
  what does not make one, and that a table summed over runs shows a border which single runs cross often.
- Condition carried: a walk with turnover that stops at marked points from one side (S8a-20): a choice. That a
  nested look in the table needs no tree: carries as a caution on reading the table.
- Size carried: with q small, the field's 2 to 4 means the added part is 1 to 3 times the base [mine]. The ratio for
  code is the record's measurement 14, after the correction of S8a-24.
- Group: 9 (d).
- Competes with, depends on: the record's group 1 (fixed borders with a margin; a read across a border as "the
  measure of whether the margin was wide enough"): a border of this kind leaves the base reads across it standing
  (list c); S8a-20; S8a-22 (the other organiser, on the same scales).
- Opened: `tree\chromatin\mirny-dekker-2021\text.txt` lines 165 to 232; `tree\chromatin\dekker-mirny-2024\text.txt`
  lines 340 to 406.

### S8a-20. The scanner: a walker that takes in the thread from where it lands until it lets go or is stopped; reach is speed times stay
- From: `FIELD-TREE-chromatin.md`: A9-077 (CR-B, lines 34 to 38), A9-079 (CR-B, lines 43 to 44), A9-080 (CR-B, lines
  44 to 45), A9-081 (CR-B, lines 45 to 46). `ACC-P18`: P18-3 (lines 126 to 134), P18-7 (lines 174 to 184, 545 to
  551), P18-10 (lines 211 to 217), P18-39 (lines 92 to 111).
- In the field: "a molecular motor binds the chromatin fiber ... and reels it in from one or both sides forming a
  progressively larger loop" (`mirny-dekker-2021` line 182) [opened]; when it lets go, "the loop is left to
  diffusively fall apart" (P18-3). **Sizes:** "loop extrusion is fast: ~1–3 Kb/sec", on bare DNA and "in live
  cells"; "forces of 0.1-1pN suffice to stop extrusion"; it is blocked by other machines on the thread and by one
  protein that stops it from one side; "~50% of chromatin is located in extruded loops at any moment"; single
  barriers "are permeable and loops that bridge two CTCF sites are rare and transient" (`dekker-mirny-2024` lines
  274 to 289) [opened]. The motor "exchanges every 5–20 min"; loops of "∼100–200 kb" are inferred from the contact
  curve and "have not been directly observed in vivo"; contact is raised most below 3 Mb; stripes run "up to ∼1–3
  Mb" (`mirny-dekker-2021` lines 165 to 167, 206 to 212) [opened]. Two texts differ on speed: the 2019 review has
  "~10–50 kb/min" (P18-7) [account], the 2024 text 1 to 3 kb a second, which is 60 to 180 kb a minute; bacteria 25
  to 50 kb a minute in one and about 1 kb a second in the other [opened]. **Law:** a loop grows at the speed for
  as long as the motor stays, so its reach is at most speed times stay: 50 to 1,000 kb on the 2019 figures, 300 to
  3,600 kb on the 2024 ones, against the inferred 100 to 200 kb [mine]; what ends a loop sooner is named by the
  texts: barriers, other machines, other motors. **When two motors meet** "they can block each other ..., one
  triggering unloading of the other ..., or they can bypass each other and thus forming more complex overlapping
  loops" (`dekker-mirny-2024` lines 292 to 295) [opened]. **What it is for:** "the dynamic process of extrusion ...
  can be more important than the loops it produces"; it brings distant elements together "more reliably than 3D
  search alone because it acts strictly in cis"; contacts "can be controlled by placing CTCF barriers between
  elements that should not interact"; a motor held on one side "can continue reeling DNA in on the other side, thus
  scanning long genomic regions", so that one place meets many in turn and one is chosen; barriers "can direct
  scanning in a particular direction", which attraction and search in space cannot (`mirny-dekker-2021` lines 223
  to 232) [opened]. It is needed for the answer to a new signal: the motor "is necessary for the expression of
  inducible genes" and has "limited effects on steady-state transcription" (P18-10) [account; the old account's
  wording "dispensable for the maintenance" was looked for at the lines opened and not found there]. A loop brings
  a far switch to its gene, and the anchors of loops that differ between cell types are often at the genes that
  differ (P18-39). Conditions: single loops cannot be told from other contacts in one cell; the molecular working
  "remains enigmatic".
- In the kit: a walk that starts at a place and takes in the code on both sides of it, to assemble what a worker
  sees or to find the partner of a place. As rules: its reach is its rate times its stay, less what stops it; a
  stop acts on a walk coming from one side; two walks that meet block, pass, or one ends the other.
- Law carried: reach is at most rate times stay, in tokens or map nodes [mine: speed as the rate of intake, the stay
  as the walk's budget]. The three outcomes of a meeting carry as three makes of view: blocked walks give
  consecutive pieces with a common edge; passing walks give overlapping views; unloading leaves one view. The
  record's 9 (d) has the scanning and its use for the new; added here are the reach with what bounds it, the
  meeting rules, and "strictly in cis": a walk along the thread meets only what the structure connects, which is
  the stated reason it is more reliable than search in space.
- Condition carried: stops placed on the map, acting from one side: a choice of the kit. Paid for when the need is
  new: carries with the record's 9 (f) (what is planned and what has become habit). The stall force has no
  counterpart.
- Size carried: the field's speed, stay, loop size and the half of the thread in loops are its own. For the kit the
  rate and the budget of a walk are not measured; the misses of a view made so are a measurement (list e, 6).
- Group: 9 (d) (touches 9 (a)).
- Competes with, depends on: the record's 9 (a) (a view made by opening nodes of a tree of summaries by a rule of
  error) and 9 (c) (finding like cases by tags, a search in space): list d, 6; S8a-19 (the border such a walk
  makes); S8a-21; S8a-22 (which it blurs).
- Opened: `tree\chromatin\mirny-dekker-2021\text.txt` lines 165 to 232; `tree\chromatin\dekker-mirny-2024\text.txt`
  lines 262 to 301.

### S8a-21. One mechanism, two states, one setting: passing loops for reading, a row of loops without gaps for moving
- From: `FIELD-TREE-chromatin.md`: A9-083 (CR-D, lines 53 to 57). `ACC-P18`: P18-8 (lines 186 to 191), P18-9 (lines
  195 to 209, 589 to 591), P18-35 (lines 356 to 366, 433 to 442).
- In the field: "the residence time of condensin II on chromatin is much longer ..., leading to more stable
  extruded loops. Tightly packed arrays of stable loops lead to rod-shaped mitotic chromosomes"; the other motor's
  "more transient" loops "and their lower density along the chromosome" give an open chromosome in which the
  grouping by kind can form again; with the unloading factor removed, resting chromosomes "form so-called
  vermicelli chromosomes that resemble prophase threads", so "similar mechanisms are at play in interphase and
  mitosis but ... implemented in quantitatively different ways"; one cell type lowers the unloading factor to get
  "larger and more stable loops genome-wide" for contacts across "the 2.8-Mb-long" stretch (`mirny-dekker-2021`
  lines 395 to 405, 442 to 445) [opened]. **Sizes:** "a gapless array of consecutive loops, achieving ~1000-fold
  lengthwise compaction"; loops grow through the entry into division, then loops inside loops; the groups by kind
  and the domains are lost on the way (P18-9) [account]. The pattern of kinds is gone in "<15 min" and returns over
  "∼2–4 h" (`mirny-dekker-2021` lines 98 to 99) [opened]. A requirement from theory: such compaction "requires
  two-sided extrusion" (P18-8) [account]; motors are "either one-sided or two-sided" (`dekker-mirny-2024` line 275)
  [opened]. In the packed state the fold is "a locus and tissue-independent folding state"; shapes special to a
  cell type are "almost entirely limited to interphase"; after division about 30 % of the edge domains lie at the
  edge and which ones is "stochastically inherited" (P18-35); in the dense state the loops are at no repeatable
  place (A9-083) [account]. Conditions: the two-sided requirement is one preprint's result; whether grouping by
  kind is switched off at division or only overridden "is not known".
- In the kit: two states of one store of code or record. Reading: views made by passing walks, borders at marked
  places, groups by kind present. Moving: the whole taken up in consecutive pieces with no gaps, at no particular
  places, with every order special to the job gone. As a rule: one setting, how long a walker stays, moves the
  store from one state to the other.
- Law carried: cover without gaps needs walkers that extend to both sides and stay long. The cost of the switch
  carries in its direction: what the reading state holds is lost in minutes and regained in hours, 8 to 16 times
  longer [mine: 2 to 4 h over 15 min]. The kit has the same direction by another cause: a cached prefix lapses
  five minutes after its last hit (Q4) and is regained by writing it again (Q3) [mine]. The moving state's nearest
  counterpart is the record's cut by rule into consecutive pieces (group 1).
- Condition carried: in the field the gapless pieces lie at arbitrary places because nothing reads the thread in
  that state. The record's cut by rule is read by workers: that condition is broken, and S8a-19 says what follows
  (reads across an arbitrary border stay at the base rate). One mechanism for both states is the field's economy,
  not a requirement.
- Size carried: about 1,000-fold in length; under 15 minutes to lose and 2 to 4 hours to regain; a change of stay
  alone reaching 2.8 Mb. For the kit the cost of writing prefixes again after a new cut is a measurement (list e,
  8).
- Group: 9 (d) (touches 1).
- Competes with, depends on: the record's group 1, point 2 (the cut by fixed borders into more pieces than slots):
  list d, 7; S8a-20; S8a-22.
- Opened: `tree\chromatin\mirny-dekker-2021\text.txt` lines 76 to 101 and 390 to 446;
  `tree\chromatin\dekker-mirny-2024\text.txt` lines 262 to 301.

### S8a-22. Grouping by kind: like meets like wherever it lies; a weak pull is enough, a short block does not hold, and the scanner blurs it
- From: `FIELD-TREE-chromatin.md`: A9-076 (CR-A, lines 23 to 32), A9-082 (CR-C, lines 48 to 51), A9-087 (CR-G, lines
  72 to 74), A9-089 (CH2, line 81), A9-095 (CH8, line 87), A9-099 (CH12, line 91), A9-100 (CH13, line 92).
  `ACC-P18`: P18-11 (lines 221 to 234), P18-13 (lines 240 to 242), P18-14 (lines 244 to 251), P18-45 (lines 306 to
  320).
- In the field: "active and open chromatin interacts with other active and open loci, along the same chromosome
  (cis), and between chromosomes (trans). Similarly, inactive loci interact with each other". **Law:** "a
  phenomenon of microphase separation i.e. ... a polymer ... made of blocks of A and B monomers (or more types)
  forms spatially separated domains, sizes of which depend on the sizes of blocks in the sequence"; the pull is
  mostly among the closed kind, "affinities between euchromatic regions being much weaker" (`dekker-mirny-2024`
  lines 183 to 213) [opened]; "Even weak attraction between monomers of the same type is sufficient" (P18-11).
  **Sizes:** squares of "∼0.1–2 Mb"; sub-kinds "as small as several kilobases"; the grouping holds "even when
  chromatin is fragmented to an average size of 10–20 kilobases", and below 6 kilobases the pieces "dissociate
  within tens of minutes", the closed kind more slowly; there are more kinds than two, "not necessarily
  universally present", each with "a characteristic combination" of marks (lines 187 to 220; `mirny-dekker-2021`
  line 97) [opened]; one silent kind is "almost universally marked by four of the 53 mapped proteins" (P18-45). It
  is slow, "as [it] involve[s] all nuclear chromatin", and in fast-dividing cells partly set by where things lie
  after division (P18-13). It cannot be steered: such contacts "can be hardly controlled by insulators or
  established in a specific direction" (`mirny-dekker-2021` lines 230 to 231) [opened]. **The two organisers pull
  against each other:** with the motor removed the grouping "gets stronger and finer, and better follows patterns
  of histone modifications"; "Longer compartment regions got split into shorter regions"; a longer stay of the
  motor weakens it; "short compartmental regions are more sensitive to extrusion than long ones"; the cause is
  "not owing to loops per se, but rather owing to the active process of extrusion that 'stirs' and mixes" (lines
  80, 329 to 346) [opened]; the effect is strongest "on short (<100Kb)" stretches and holds "irrespective of
  extrusion barriers" (P18-14) [account]. A stretch's kind is one number, best predicted from the marks along the
  thread where the motor is absent (A9-099); stopping the reading of genes "has only minor effects" on the fold
  (A9-087, A9-100) [account, not opened]. Conditions: the molecules that make the pull "are not known in detail";
  whether grouping drives activity or follows it is open in both reviews. The old account's "in each cell a
  different configuration" and its round-2 figures for A9-089 were not opened.
- In the kit: a second way of putting places together, by kind, wherever they lie in the tree. As rules: places of
  one kind are given what their kind shares; the pull may be weak; a group below a certain size does not hold; the
  grouping cannot pick one partner or take a direction.
- Law carried: the sizes of groups follow the sizes of the runs of one kind in the ordering. The competition
  carries with its size relation: where a walk (S8a-20) and a grouping by kind both act, the groups shorter than
  the walk's reach are the ones washed out, the more the longer the walk stays. **One thing has no direct
  counterpart:** in the field the two organisers overlap on the same scales (S8a-19); the kit's cache is by exact
  prefix (Q4), so a request has one chain of prefix, and a place can have its neighbourhood's text and its kind's
  text both cached only if one lies inside the other [mine]. For the kit's own threshold of a group that pays:
  from S8a-2, P (w + n r) is below n P when n is above w / (1 - r) [mine]; that is a count of members, where the
  field's threshold is a length.
- Condition carried: kinds marked on the thread itself: in the kit a program would have to mark them (the field
  needs few marks for a kind: four of 53). Not driven by current use: carries as the field states it.
- Size carried: the field's 6 against 10 to 20 kilobases is 30 against 50 to 100 of its repeating units of about
  200 base pairs [mine, with S8a-18's unit]; no counterpart. For illustration with r = 0.1 and w = 1.25 (not
  measured), a shared prefix pays from two members up [mine].
- Group: 9 (d) (touches 6 and 9 (c)).
- Competes with, depends on: S8a-19 and S8a-20 for the same place, what a place shares its prefix with (list d, 1);
  the record's group 6, point 1 (a) (one tree of prefixes) and 9 (c) (tags that keep likeness); S8a-23.
- Opened: `tree\chromatin\dekker-mirny-2024\text.txt` lines 180 to 229; `tree\chromatin\mirny-dekker-2021\text.txt`
  lines 76 to 101, 165 to 232 and 326 to 346.

### S8a-23. Where the closed part is kept is separate from whether it groups; a core that is the same everywhere and a part re-dealt by state
- From: `FIELD-TREE-chromatin.md`: A9-086 (CR-F, lines 68 to 70), A9-093 (CH6, line 85), A9-094 (CH7, line 86),
  A9-097 (CH10, line 89). `ACC-P18`: P18-12 (lines 234 to 240, 653 to 655), P18-24 (lines 549 to 553), P18-25
  (lines 562 to 574), P18-30 (lines 92 to 105, 160 to 212, 395 to 401), P18-34 (lines 303 to 342), P18-36 (lines
  413 to 455), P18-47 (lines 254 to 262).
- In the field: in cells whose closed material has lost its hold on the edge it lies in the centre, and "despite
  their inversion such nuclei are perfectly compartmentalized, demonstrating that compartmentalization is driven by
  interactions within chromatin rather than anchoring ... to the lamina" (`dekker-mirny-2024` lines 209 to 212)
  [opened]; the hold on the edge is "important for the peripheral positioning" only (P18-12). **Sizes:** about
  1,300 domains at the edge, 0.1 to 10 Mb, with borders "very sharply defined" and marked (P18-30); "about 70% ...
  constitutive ... and 30% ... facultative"; between two species "83% concordance ... (91% for the constitutive
  regions; 67% for the facultative regions)"; within the core the letter content of the thread is "a strong
  predictor" of what lies at the edge (P18-34) [account]. What lies at the edge is "poor in genes, and mostly
  transcriptionally silent" (`dekker-mirny-2024` line 182) [opened]; the course notes say both that and its
  opposite (their lines 104 and 192), and the second agrees with the text opened. Placing and closing are two
  steps: "some regions will localize to the lamina in the first differentiation but won't become repressed until
  the second"; a region tied to the edge by force became silent "in half of the cases" (P18-36). Closed means not
  reachable: active genes lie in the open form "so that enzymes of replication and transcription have easier
  access", the others "obscured by additional chromatin proteins" (P18-47); how the closed groups silence is "not
  known" (A9-097) [account]. In one model the work is done in a layer "<200 nm" thick at a territory's surface
  (P18-25); a gene switched on may move inward on an opened loop, "in other cases ... in the opposite direction or
  remain in place" (P18-24) [account]. Edge position is not handed on exactly from one cycle to the next, and what
  the hold on the edge is for is "largely unknown" (A9-086) [account]. Conditions: neither review gives what
  opening or closing a stretch costs, or a rule for which stretch is closed (the old account's section 4). The old
  account's round-2 share for A9-094 (64 % of the thread in silent states) was not opened.
- In the kit: three things that the field keeps apart: whether a stretch of code or record is open to a worker or
  closed; which like stretches go together; where the closed part is kept. As rules: placing is separate from
  grouping; of what is kept closed, a core is the same for every kind of job and a part changes with the kind.
- Law carried: none; the texts state shares, not a law. The shares carry as a make-up: a core that is fixed and
  can be told from a static feature of the text, and a part set by the state. That placing comes before closing
  and by itself closes half carries as a caution: where a stretch is kept does not settle whether it is needed.
- Condition carried: a feature of the text that predicts the core: not known for code. No law of the field says
  how much to keep closed; the record's 9 (b) has allocation laws from other fields.
- Size carried: 70 % core and 30 % variable; the core kept 91 % and the variable part 67 % between two species.
  For the kit the share of places that no job reads, against those read by some kinds of job only, comes from the
  registered reads over several jobs (list e, 3).
- Group: 9 (b).
- Competes with, depends on: the record's 9 (b) (a fixed store allocated by frequency, nothing for the rare) and
  group 2 (what is loaded ahead); S8a-22.
- Opened: `tree\chromatin\dekker-mirny-2024\text.txt` lines 180 to 229; `tree\chromatin\mirny-dekker-2021\text.txt`
  lines 76 to 101.

### S8a-24. The table of contacts as a measurement: a sum over many cells, corrected by balancing, read against a base
- From: `FIELD-TREE-chromatin.md`: A9-092 (CH5, line 84), A9-098 (CH11, line 90). `ACC-P18`: P18-1 (lines 65 to 75,
  118 to 122), P18-15 (lines 253 to 267), P18-16 (lines 269 to 286), P18-32 (lines 248 to 281), P18-33 (lines 286
  to 293, 374 to 383), P18-40 (lines 29 to 38, 135 to 143), P18-42 (lines 172 to 177), P18-43 (lines 114 to 132,
  180 to 193), P18-44 (lines 196 to 270), P18-46 (lines 273 to 397).
- In the field: a contact is that two places were near "in one cell"; the map is their sum "from millions of
  cells"; it is "a continuous signal" that "cannot be reduced faithfully to a set of isolated peaks", and "the
  strength of a peak ... does not indicate the temporal stability of the underlying interactions" (P18-1).
  **Law of correction:** "Oi,j = Bi Bj Ti,j where the sum of all relative contact probabilities Ti,j for each bin
  equals 1. The biases are only assumed to be multiplicative. This is solved by matrix balancing, or proportional
  fitting by an iterative correction algorithm" (`mit-6047-compiled` chapter 22, lines 276 to 281) [opened; the
  multiplication signs are lost in the copy]. The other way names each bias (the piece's length, its letter
  content, its uniqueness) as a factor (lines 271 to 275) [opened]. The advice: use both, "as this eliminates the
  possibility of making a discovery that is dependent on the type of bias-removal method" (P18-44). **Resolution:**
  the size of the cut pieces sets it (one cut every 4^6 = 4,096 letters, about a million pieces); counts are then
  pooled in bins of 1 kb to 1 Mb for "a more robust and less noisy signal ... at the expense of resolution"
  (P18-40); what is seen changes with it: domains at about 100 kb, dots and stripes only finer, two kinds at a
  megabase and many at kilobases (A9-092) [account]. **Noise:** 22 % and 12 % of the pairs between chromosomes in
  two runs lay evenly over the pieces and were dropped (P18-43). **A neighbour effect:** one specific contact
  brings its neighbours near too, so "only the highest peak should be considered" (P18-42). **A specific contact**
  is "an enrichment of observed contact frequency over the baseline established by the compartmentalization and
  extrusion-mediated patterns" (P18-15). **From the table back to a shape:** contact and distance are "strongly
  anticorrelated" and their relation "remains unknown" (P18-16); it "is an inverse problem" (P18-33); "Likely,
  there does NOT exist a single chromatin conformation"; a population of structures is fitted, and "Not every
  single structure needs to be compatible with the observed data ..., but rather the full population" (P18-46)
  [account]. The old account's count of pairs needed by resolution (A9-098: 10 million at 1 Mb, 200 to 300 million
  at 40 kb, 5 billion at 5 kb) is from round-2 texts that are not in this round's folder: looked for, not found,
  not carried as a size.
- In the kit: the table of registered reads: for a worker at place i, each place j it read, summed over requests
  and jobs (the record's 9 (d) names it as the kit's contact map). As rules: the raw count is corrected for each
  place's own visibility before any ratio is read; a specific link is what stands above the base of distance and
  kind; a high count does not say how often the link is used within one job; a finding has to stand under two
  corrections.
- Law carried: O_ij = B_i B_j T_ij with every row of T summing to 1 carries as it stands, counts being counts: B_i
  becomes a place's own readiness to be read (its length, its being an entry point, its being read by every
  worker), T the relative need. The base against which a link is judged is S8a-17's power of distance and
  S8a-22's kinds. The peak rule and the two-corrections rule carry as rules of reading.
- Condition carried: bias that multiplies per place: assumed in the field, not shown for reads of code. A table
  large enough for the bins used: the finer the place (a symbol against a file), the more jobs it takes; the
  field's counts were not opened. The table gives no single structure: what depends on what, read from it, is a
  population over jobs.
- Size carried: an even background of 12 to 22 % of the far pairs in the field. Nothing can be computed for the
  kit before a table exists (list e, 2).
- Group: new: the read table as a measurement.
- Competes with, depends on: the record's 9 (d) and its measurement 14 (reads inside a border against reads
  across), which this corrects (list c); S7's new group on measuring the result; S8a-17; S8a-19; S8a-22.
- Opened: `tree\chromatin\mit-6047-compiled\text-ch22-chromatin-interactions.txt` lines 266 to 281.

### S8a-25. A count carried on the thing itself and used up by copying
- From: `ACC-P18`: P18-27 (lines 604 to 651).
- In the field: copying runs one way, and the last short piece of one strand cannot be started, so "a small amount
  of DNA is lost each time the cell divides". The ends carry repeats that take the loss: "a small section of
  telomeric sequences is lost ..., thereby protecting genetic information". When they are "critically short" the
  cell stops dividing or is removed: this sets "the maximum number of times a cell can divide". An enzyme restores
  the ends in cells that divide regularly; a second way trades length between copies, so "one set of daughter cells
  will have shorter telomeres, and the other set will have longer"; restoring without bound goes with unchecked
  division. **Law**, in words only: a fixed loss at each copy against a finite store, ending at a limit. Sizes: the
  short pieces are "about 100-200 nucleotides"; the ends hold "300-8000 repeats" of six letters [account]. The text
  gives the store's size and not the loss per division, so no number of divisions is stated or computed here.
- In the kit: a count carried on a place or a proposal, taken down by one at each remake or copy and inherited by
  what is made from it. As a rule: at zero the line stops (held or discarded), and the count is restored only for
  named lines.
- Law carried: left = store - copies x loss; stop at zero [mine: the field's words as a formula]. What it adds to
  the record's group 3, point 4 (one or two tries, then discard) is where the count sits: on the item, travelling
  with it between workers (the record's group 8), not in the worker or the dispatcher. No counterpart: a store
  made of expendable material that takes the loss in place of the content.
- Condition carried: a loss that is the same at every copy: a choice. A restoring step limited to named lines: a
  choice.
- Size carried: none; the record's figures for tries come from other fields.
- Group: 3 (touches 7 and 8).
- Competes with, depends on: the record's group 3, point 4 and group 7, point 6 (a best number of passes); S8a-15.
- Opened: account only.

---

## (a) Entries not carried

38 entries in seven groups, each with its reason.

1. **Notes of what was not read, not mechanisms** (4): A9-102, A9-103, A9-104, A9-105. They record what no text
   read holds, and what is unread or not had. Still so after this session: of `dekker-mirny-2024` I opened lines
   180 to 229, 262 to 301 and 340 to 406; the rest of its unread two thirds stays unread (a line found in passing,
   502, gives the motors' speed as 1 to 2 kb a second and belongs to that part). Not had: a chapter of a standard
   cell-biology textbook.
2. **Rows of the old account for which the texts hold nothing** (2): A9-096 (how a stretch changes its state:
   "neither text treats" it) and A9-101 (the order of the thread rearranged in domains over evolutionary time:
   "nothing"). There is no law, condition or size to carry.
3. **The physics of the fluid and of the wall** (19): P35-4 (shear stress across a tube), P35-5 (the viscosity of
   blood), P35-9 (Reynolds number), P35-10 (wall tension), P35-11 (the wall's real mechanics), P35-13 (the pulse
   wave), P35-14 (reflection at a branching), P35-15 (the store's decay from many reflections), P35-16 (pulsing
   flow), P35-17 (entrance length), P35-18 (flow at curves and forks), P35-19 (turbulence), P35-21 (the cell-free
   layer), P35-22 and P35-23 (hematocrit and apparent viscosity in narrow tubes), P35-24 (the uneven split of cells
   at a fork), P35-26 (the continuum equations), P36-15 (Reynolds number by tier), P36-16 (blood as two phases).
   Their quantities (viscosity, shear rate, the numbers of Reynolds and Womersley, wall tension, wave speed,
   hematocrit) have no counterpart in the kit, and a likeness is not carried. Two notes. The one consequence of
   reflection at a branching that is used here, the ratio that keeps area, is taken from the entry carried in
   S8a-4. The uneven split of cells at a fork is a law of how a mixture divides by flow; the kit hands out by list.
4. **Exchange across the wall of the end unit, and the separate return for what is left over** (5): P36-8, P36-10,
   P36-23, P36-24, P36-25. The laws are of pressures on two sides of a wall and of diffusion by the size of a
   molecule. The likeness is plain (a small remainder of two large opposite flows, taken back by its own one-way
   path with filters to one point of re-entry) and stands near the record's section 5, row 3 (work found while
   working); it has no law in the kit's quantities and is not carried. The sizes are in list (b).
5. **The field's molecules, tools and open questions** (4): P35-67 (which molecules sense the flow), P35-68 (how
   single cells and segments are looked at), P36-53 (three open questions; that a part studied apart "lacks the
   integrity of the vascular network"), P36-70 (a mechanism changed by degrees in a model, where its removal "leads
   in some cases to extreme and unspecific reactions"). Statements about the field's own actors and methods, with
   no law or size for the kit.
6. **Chromatin: the strain of winding and the cut that relieves it** (3): P18-18, P18-19, P18-20. The law is the
   keeping of a count of windings that only a cut can change, by one a cycle; the kit has no such count. The
   likeness stands near the record's "fault that belongs to two places". The formula itself appears only in parts
   of the page that the page marks as written by a language model.
7. **Chromatin: rival pictures of how territories meet** (1): P18-26. The text gives them as hypotheses: "Given the
   lack of experimental evidence supporting these models". No law, no size.

## (b) Plain facts and limits that are not mechanisms

| fact | value | place |
|---|---|---|
| Pressure drop across the lungs and across the body's circuit | about 10 and about 100 mmHg; the lungs' resistance about a tenth | `ACC-P35` P35-2, lines 269 to 271 |
| Pressure in the aorta; mean | 120 over 80 mmHg; 93 | `ACC-P36` P36-2, P36-4 |
| Pressure in the capillary (three texts differ) | about 30 mmHg; 35 falling to 15; 30 falling to 10, mean 17.3 | P35-7; P36-8; P36-24 (figures as the copy stands) |
| Net push across the capillary wall | 13 mmHg out at one end, 7 in at the other, 0.3 out on average; about 2 ml a minute | P36-24, lines 775 to 837 |
| The separate return (lymph) | about 120 ml an hour; "as much as 3L per day" | P36-25, line 912; P36-10, line 286 |
| Number of capillaries (two scopes) | about 10^9; about 10 billion with 500 to 700 m2 of surface | P35-6; P36-21 |
| Distance from a cell to a capillary | most within 20 to 30 micrometres; reach of oxygen 20 to 200 | P36-21; P35-27 |
| Capillary: width, wall; smallest vessel a red cell enters | 4 to 9 and 0.5 micrometres; 2.7 (another text: near 3) | P36-21, P36-16; P35-22 |
| Wall thickness over radius | arteries 0.1 to 0.2; veins 0.02 to 0.05; capillaries almost 0.5 | P35-10, lines 800 to 802 |
| Reynolds number | about 740 in a dog's aorta to 8 x 10^-4 in capillaries; smooth flow up to about 2,400, jets 300 to 400 | P35-9; P35-19 |
| Speed of the pulse wave (two texts differ) | aorta 4 to 6 m/s; or 3 to 5, large arteries 7 to 10, small 15 to 35 | P35-13; P36-18 |
| Blood | about 45 % cells by volume; about 3 cP; steady above about 100 per second of shear | P35-5; P36-16 |
| Apparent viscosity in narrow tubes | falls below about 300 micrometres, rises steeply near 3 | P35-23 |
| Share of flow below which a side branch gets no cells | 0.029; 0.058 | P35-24, lines 1469 to 1472 |
| Passage through capillary pores against water (pairing by order) | salt 0.96, glucose 0.60, albumin 0.001 | P36-23, lines 684 to 704 |
| Veins | more than 60 % of the blood; about 8 times more distensible; a loss of up to 20 % covered | P36-20; P36-17 |
| Pressure at the feet | 90 mmHg standing still, 25 walking | P36-20 |
| Alarms | below 80 mmHg; below 60 mmHg, up to 250 mmHg for up to 10 minutes | P36-36 |
| High pressure defined | mean above 110 mmHg against 90 | P36-38 |
| Wall shear stress | near 10 Pa in mice to under 1 Pa in humans; 1 to 7 dyn/cm2 in human arteries | P35-8; P35-64 |
| Turnover of the cells lining a vessel | about 30 to 300 days | P35-42, line 307 |
| Metabolic rate against body mass | exponent near 3/4; 0.88 at maximal rate (contested) | P35-44 |
| The model's network | 24 widening levels above the capillaries (two daughters), smallest mammal 25 levels and about 1 g, humans about 34 | P35-53 |
| The tree search's settings | 10^8 steps; 500 nodes about 30 minutes, 5,000 about 11 hours, one thread | P36-57 |
| Thread and nucleus | 2 m in about 6 micrometres; length to width over 10 million to 1 | `ACC-P18` P18-37; P18-17 |
| The bead | 146 or 147 base pairs, 1.65 or 1.67 turns; linker about 50 or about 80; 11 nm; the 30 nm coil unconfirmed in cells | P18-21, P18-28, P18-48, P18-23 |
| The loop motor | 1 to 3 kb a second (2024) or 10 to 50 kb a minute (2019); stays 5 to 20 minutes; stopped by 0.1 to 1 pN | S8a-20 (opened) |
| The thread's movement | about 1 micrometre in 24 hours; 0.5 Mb tries its shapes in about 40 minutes | S8a-17 (opened) |
| Grouping by kind at division | gone in under 15 minutes, back over 2 to 4 hours | S8a-21 (opened) |
| Domains at the edge | about 1,300; 0.1 to 10 Mb | P18-30, lines 173 to 180 |
| The thread's ends | 300 to 8,000 repeats of six letters | P18-27, line 614 |
| The cut of the measurement | one every 4,096 letters, about a million pieces; bins 1 kb to 1 Mb | P18-40 |
| Length over which the thread stays unbent | about 50 nm, about 150 base pairs | P18-41, line 167 |
| A text on disk that no account covers | `tree\vessels\murray1926-I` holds one file of 1,817 bytes (a stub, not the paper) | looked at, 10 December |

## (c) Statements of `TRANSFER.md` that these accounts contradict or sharpen

| lines | statement | what these accounts say | where |
|---|---|---|---|
| 1212; 1376 to 1377 | "Blood-vessel branching. No account was written in this round. Nothing is carried." | Two accounts now exist (144 entries); 116 of them are carried | S8a-1 to S8a-16 |
| 939 to 940 | "No law carries; both reviews call the fold's use largely open." | The second half stands (opened). The first is sharpened: three laws of the field are in the accounts with their sizes: contact as a power of distance with two reference values, the balanced table, reach as speed times stay. Each still needs the kit's own measurement | S8a-17, S8a-24, S8a-20 |
| 934 to 935 | "What is near along the chain is near in space at every scale" | Below about 10 Mb, as a power near 1 to 1.2; a chain without the constraint gives 1.5 (opened) | S8a-17 |
| 935 | "a border shifts the odds of contact two- to three-fold" | "around 2–4-fold" in the 2019 review; the two-to-three wording was not found at the lines opened | S8a-19 |
| 938 to 939; 1336 | "The ratio of reads inside to reads across is a thing to measure (v2's registered reads are the contact map)" | A raw ratio carries each place's own visibility; the field balances the table first and judges against a base; and a summed table does not say how often within one run (the ends of a mapped loop are together in a tenth of cells; a stable contact about once a day) | S8a-24, S8a-19 |
| 325 to 326 | "a registered read across a border is the measure of whether the margin was wide enough" | A border of the field's kind lowers contact across it two to four times and leaves the base contact standing; reads across are expected at any such border | S8a-19 |
| 1209 | "One mechanism has two regimes, switched by one setting" (a pointer) | With its sizes, the two-sided requirement and the cost of the switch. The rows left as pointers there (grouping by kind, the contest of the two organisers, placing, use) are carried | S8a-21; S8a-22, S8a-23 |
| 903 to 905 | "the prefix ... grows as the logarithm of the code's size" | That is the case of equal text at every level. With parents larger than children the path grows as a power; with parents smaller it is bounded | S8a-3 |
| 650 to 651 | "The centre that does bind is one made of model turns: the planner, whose service time is minutes." | Continuity gives the bound in numbers: a level of N_k units may hold a place N_k / T | S8a-1 |
| 652 to 654 | "The rate is set at the bottleneck ... Starts are pulled by its free capacity." | The vessel field holds one head at the source, leaves each rate local and places the valve by share of resistance: a second mechanism for the same place, not a refutation | S8a-8, S8a-9 |
| 655 to 656 | The set point "is the limit less the reading error and less the largest rise between two readings" | A correction of fixed size or in proportion leaves a residue (15 of 100 in the field); the level is held by a slower loop that integrates; the fast loop resets | S8a-10 |
| 386 to 387 | "three to five times more than will be used; an unused one is dropped at no cost" | In this field the excess exists because placing is random, and comes with a test for removal; excess with weak removal gives a dense, badly supplied network | S8a-14, S8a-13 |
| 576 to 579 | "Passing variants that did not win are kept, tagged." | This field has a third treatment of a loser: its material moves into the one that stays (95 % of removals) | S8a-15 |
| 550 to 551; 1292 | Dominance: the earliest wins and starves the rest | The same form inside this field (growth by use alone, under a fixed total: one path takes all), with the field's cure: a signal of unmet need and a count passed up from below | S8a-12, S8a-13 |
| 477 to 478 | "A place gets one or two tries at its check" | Where the count sits: on the item, inherited by what is made from it | S8a-25 |
| 677 to 678 | "The rules are for steady running; a job starts empty and ends empty" | The same limit holds for the vessel field's rule of growth: "steady state only" | S8a-12 |
| 719 to 720 | "The arrangement that approaches it is a tree of prefixes" | Chromatin's two organisers (near, and of a kind) overlap on the same scales; a cache by exact prefix admits them only nested | S8a-22 |

## (d) New places where two mechanisms compete

| # | the place | one mechanism | the other | what would settle it |
|---|---|---|---|---|
| 1 | what a place shares its prefix with | its neighbours along the code (S8a-19, S8a-20) | its kind, wherever it lies (S8a-22) | the read table after balancing (S8a-24): the share of a place's needs explained by distance and the share explained by kind; and Q4, since one chain of prefix lets only one be the outer |
| 2 | who sets an area's rate | a dispatcher that pulls starts by the bottleneck's free capacity (the record's group 5, point 3) | each area draws by its own need against one head held at the root (S8a-9); or capacities that grow and shrink by a local rule (S8a-12) | whether the meter binds (then local draws take from each other: S8a-7); and how many sensitivities the local rule needs set (seven in the field's model) against the loss from constant set points |
| 3 | what becomes of the loser of two parallel paths or attempts | stopped and dropped (v2); kept as a spare (the record's group 4, point 6); discarded and made again (group 3, point 4) | its material moved into the one that stays (S8a-15) | whether what the loser holds is usable by the winner without undoing the independence that later looks and spares need (Q9) |
| 4 | where the excess is put | in starts a program prepares from the map (the record's group 2) | in paths started at random where need passes a threshold, then tested for redundancy (S8a-14) | the share of a job's places that the map cannot name before the round (v2's test step 3) |
| 5 | the shape of the tree of work | every leaf under one root (the record's group 5, point 1, for the hand-out) | a branching of areas; or one trunk passing each leaf (S8a-5); the record's group 6 has a branching for the text | how a unit's cost rises with the leaves below it and how the cost per leaf of shared text falls: the two exponents of S8a-4, measured |
| 6 | how a worker's view is put together | by opening the nodes of a tree of summaries by a rule of error (the record's 9 (a); S7) or by likeness (9 (c)) | by a walk from the place along the structure, with stops (S8a-20) | misses per token of view, each way, on the same places |
| 7 | where the borders of pieces fall | at arbitrary places, the whole covered without gaps (the record's group 1; S8a-21's moving state) | at marked stops, with passing walks (S8a-19, S8a-21's reading state) | what the piece is for: the field uses the first only where nothing reads the thread; reads across each kind of border, from the table |
| 8 | growth of what is used most | winners expanded (the record's group 4) | the same rule tips into one path under a fixed total unless need is signalled (S8a-12, S8a-13) | one run under a binding meter with two parallel areas, with and without the signal of need |
| 9 | where the sharing valve sits | at the bottleneck (the record's group 5, point 3) | one tier above the leaves, at the level that holds most of a place's waiting (S8a-8) | a place's waiting time by level, measured |

## (e) What would have to be measured, cheapest first

1. **From logs already kept, with no new run.** For every unit of a finished job's tree: its own tokens and time
   against the sums over everything below it (S8a-6); the tokens first given at each level and the ratio n rho
   between levels (S8a-3); the share of a place's elapsed time after its write (S8a-11).
2. **The read table.** From registered reads over several jobs: the table balanced (S8a-24); the power a of reads
   against distance, along the file tree and along the map (S8a-17); the ratio of reads inside a border to reads
   across it after balancing (S8a-19); the share of needs explained by kind (S8a-22). This is the record's
   measurement 14 with the correction and the fit added.
3. **The fixed core.** The share of places no job reads, against those read by some kinds of job only (S8a-23),
   from the same table.
4. **Waiting by level.** For a place, the time held at each level of the tree, against N_k / T (S8a-1), and the
   level that holds most of the waiting (S8a-8).
5. **The two exponents of a unit's cost.** How waiting at a unit falls and how what it holds ready rises as its
   capacity is changed (S8a-4); needs runs at several capacities.
6. **A view made by a walk.** Its misses per token against a view made by the opening rule, on the same places
   (S8a-20).
7. **Parallel paths before one stalls.** The ratio of use between two paths on the same leaves, and whether a fall
   in use comes before a stall (S8a-15).
8. **After a new cut.** The tokens to write prefixes again against what the lapse saves (S8a-21, S8a-14).
9. **Growth by use under a binding meter.** Whether two parallel areas tip into one, with and without a signal of
   need (S8a-12, S8a-13); it needs a run in which the window binds.
