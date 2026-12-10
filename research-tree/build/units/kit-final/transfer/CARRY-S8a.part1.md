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
