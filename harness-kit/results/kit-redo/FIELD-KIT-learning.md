# Field account: The designers' learning bank: how a production line is engineered, and how mixed-field information is analysed and carried between fields (kit redo, fetch stage)

Written by the fetch session 1bf6598b and its successors. In the field's own terms only: what each mechanism does
and measures, as its own text states it; nothing judged for the kit or carried over to it (brief
`KIT-REDO-FETCH.md` s.3). Each entry: (1) what it does, step by step, and the law it follows; (2) its sizes as the
text gives them, with their conditions; (3) what it depends on; (4) what it cannot do, with the case; (5) the exact
place. Texts and their files: `SOURCES-INDEX-KIT.md`. Items owed: `LOST-INVENTORY-KIT.md` section D.

**State: eleven entries (D1 and D2 together, D4, D5, D10, D9, D7, D8 by reading successor 4; D6, D15 (a), D15 (b), D17 by successor 5), all Opus, 8 December, in that order.** Group 2 of the reading order is read whole, its optional rest included. The reading order is in `FETCH-KIT-STATE.md`.

## D1, D2. Networks of queues with feedback: Jackson's theorem (Gallager, 6.262 text, s.6.7; Zukerman, queueing text, s.20.1)

Texts: new `D-learning\D1-2-gallager-6262\mit6_262s11_chap06.txt` lines 1534 to 1962 (s.6.7 and 6.7.1, 158,546 bytes for
the chapter); new `D-learning\D1-2-zukerman-queueing\1307.2968.txt` lines 14845 to 15253 (s.20.1 with its three worked
homeworks). Level: graduate textbook (MIT 6.262) and graduate open text. Read: both sections whole.

**Mechanism: the rate and queue of each station when work returns to a station it has already passed.**
1. Steps and law. k stations, each one server with exponential service of rate mu_i; work enters from outside at
   station j as a Poisson stream of rate r_j; on finishing at i, an item goes to j with probability P_ij (P_ii > 0
   allowed: "a customer that just exited returns to the same queue") or leaves with 1 - sum_j P_ij. The total rate into
   each station solves the traffic equations lambda_j = r_j + sum_i lambda_i P_ij (Zukerman eq. 514; Gallager 6.58).
   lambda_j / lambda_0 is "the expected number of visits to node i per exogenous input". With rho_j = lambda_j / mu_j < 1
   at every station, the joint steady state is a product of single-station M/M/1 distributions,
   p(m) = prod_i (1 - rho_i) rho_i^m_i (Gallager 6.72; Zukerman 516); mean queue E[Q_j] = rho_j / (1 - rho_j); delay per
   visit by Little's law E[Q_j]/lambda_j; delay through the whole network E[D] = sum_j E[Q_j] / sum_j r_j (Zukerman 519).
   The single station with feedback (return with probability p): lambda = r/(1 - p), rho = r/((1 - p) mu). The same
   result follows by treating the repeated passes as one longer service, a geometric sum of exponential times, with
   mean 1/(mu(1 - p)) (Zukerman homework 20.1): rework multiplies the load by 1/(1 - p).
   The proof (Gallager) guesses that the time-reversed process is again a Jackson network with routing
   lambda_i Q_ij = lambda_j Q*_ji and checks the balance; hence departures to the outside are Poisson and independent.
   Extensions: service rate depending on the number present (several servers, M/M/m) keeps the product form (6.75,
   6.76). Closed network (fixed number M of items, no outside arrivals): p(m) = A' prod (pi_i/mu_i)^m_i over states with
   sum m_i = M (6.84, 6.85); only the relative loads matter; the normalising constant A' is needed for throughput
   (lambda_i = mu_i Pr{m_i > 0}).
2. Sizes (worked examples, not measurements). Two stations in series with return from the second to the first with
   probability 1 - 10^-3, r_1 = 10^-8, mu = 1: lambda_1 = lambda_2 = 10^-5, delay per visit about 1 service time,
   "negligible queueing delay": the returning item "cannot wait in the queue for itself". Two stations, outside rates
   20 and 24 per second, routing 0.4/0.4 and 0.5/0.2 (self-loops included): total rates 100 and 80 per second, against
   44 entering, so the stations carry 2.3 and 1.8 times the entering load; a mean time through the network of 100 ms
   needs mu at least 134.2 per second, against 100 for bare stability (homework 20.3).
3. Depends on (Jackson's assumptions, Zukerman p.274): open network, outside arrivals Poisson; service times
   exponential and independent of arrivals and of earlier services; FIFO (Gallager: the order does not matter because
   items are statistically identical); routing chosen afresh each time, independent of the item's history, of service
   times and of other stations; an exit path of positive probability from every station; rho_j < 1 everywhere;
   infinite buffers.
4. Cannot, with the case. The flows between stations are not Poisson where there is feedback: with outside arrivals
   rare, service fast and return probability above 0.99, each outside arrival brings "a burst of many feedback
   arrivals", inter-arrival times depend on service times (Zukerman p.273). The product form holds only at one instant:
   "it is not generally true that the number of customers at one node at one time is independent of the number ... at
   another node at another time" (Gallager p.293). Routing that depends on how many times an item has passed (a fixed
   re-entrant route with classes and priorities) is outside the model; finite buffers and losses need approximations
   ("Reduced-Load Erlang Fixed-Point", Zukerman p.275). Closed networks: the constant is "tedious to calculate (even by
   computer) for large networks and large M". Neither text treats re-entrant lines with priority rules or the
   instability of stations each below capacity (inventory D1: the Kumar paper is paywalled; D2 is not covered here).
5. Place: Gallager s.6.7 (pp.288 to 293, eqs 6.55 to 6.76) and 6.7.1 (pp.293 to 295); Zukerman s.20.1 pp.272 to 279,
   eqs 514 to 519, homeworks 20.1 to 20.3.

## D4. Line optimisation: buffer space for a target rate (MIT 2.852, lectures 14 to 16, Gershwin 2007)

Text: new `D-learning\D4-6-mit2852-line_opt\line_opt.txt` (46,666 bytes; 63 slides). Level: graduate course
(the learning bank's own course). Read: whole.

**Mechanism 1: design by search with a limited budget of evaluations.** Propose a design, evaluate its performance
P_n = P(D_n), stop if satisfactory, else D_n+1 = D(D_0..D_n, P_0..P_n). "Typically, many designs are tested." Total time
= time per iteration x iterations; the literature mostly cuts iterations; time per iteration is cut by "analytical
models rather than simulations" and "coarser approximations in early iterations and more accurate evaluations later";
a termination criterion sets accuracy. "Exact optimality is not necessary, especially since the parameters are not
known perfectly." One-dimensional search on f(t) = 4 - t^2: bisection takes about 20 steps to six digits, Newton
with exact tangent 5, with approximate tangent 9 (slides 11, 13, 15). Cannot: a search "might find a local, rather
than the global, optimum" (slide 23); searching along a nonlinear constraint "is numerically difficult" (slide 21).

**Mechanism 2: swap the hard constraint for an easy one (primal and dual).** Primal: minimise total buffer space
sum N_i subject to production rate P(N_1..N_k-1) >= P* and N_i >= N_MIN. P is known only by evaluation (the
decomposition method), nonlinear, without closed form; any search must creep along the constraint P = P* "and all steps
will be small and there will be many iterations". Dual: maximise P subject to sum N_i = N_TOTAL (linear). Solved by the
projected gradient: g_i = (P(..N_i + dN..) - P)/dN, g^_i = g_i - mean(g); moving along g^ keeps the total fixed; a
one-dimensional search finds the step. The primal is then solved by a one-dimensional search on N_TOTAL until
P_MAX(N_TOTAL) = P*. Properties of P used: continuous, monotone in each N_i, "appears to be" concave;
P(inf..inf) = min_i e_i; P(N_MIN..) is about 1/(1 + sum p_i/r_i), far below. ("Duals" here is the lecturer's own,
non-standard use, slide 24.)

**Mechanism 3 (observation from worked cases): buffer space goes where buffer level varies most.** 20 identical
machines, r = .0952, p = .005, mu = 1: equal buffers of 53 give an asymmetric inventory profile; the optimum is a "bowl"
(larger buffers in the middle). A 20-machine line, one operation per minute, target .88 per minute, MTTF 200, MTTR 10.5
(isolated rate .95): no buffers gives .487 per minute (.475 with one weaker machine). Minimum total space: 430 (all
equal), 485 (machine 5 with MTTF 100), 523 (machine 5 with MTTR 21; same isolated rate .905 as the case before):
longer repairs at equal efficiency need more space. Optimal buffers sit near a weak machine; the ratio of average
level to size runs 0.3 to 0.75. "Buffer space is needed most where buffer level variability is greatest!" (slide 62).
Profit surface for a 3-machine line (r = .1, p = .01): 1000 P(N_1, N_2) less space cost, peaks near 832 (slide 63).

Depends on: a fast evaluator of P (decomposition), deterministic processing times, known r_i, p_i; buffers treated as
continuous. Cannot: the slides give no proof of concavity, and no treatment of rework or re-entrant flow. Place:
slides 2 to 5 (search), 24 to 25 (primal and dual), 26 to 42 (buffer allocation), 43 to 62 (cases), 63 (profit).

## D5. Probability, Markov processes and the hedging point (MIT 2.852, lectures 2 to 5, Gershwin 2010)

Text: new `D-learning\D4-6-mit2852-probability\probability.txt` (68,942 bytes; 128 slides). Level: graduate course.
Read: whole.

**Mechanism 1: the unreliable machine as a two-state Markov chain.** Up to down with probability p per step (rate p in
continuous time), down to up with r. Transient: p(0,t) = p(0,0)(1 - p - r)^t + p/(r + p) (1 - (1 - p - r)^t); steady state
p(up) = r/(r + p); rate when up mu gives the average rate mu r/(r + p) = mu/(1 + p/r) (slides 52 to 61, 77 to 80). Time to
failure is geometric (discrete) or exponential (continuous), memoryless, mean 1/p = MTTF; the minimum of exponentials
is exponential with the summed rate (slide 75). Steady state means "the probability distribution stops changing", not
the system (slide 48). Balance: probability of leaving a state equals probability of entering (slide 51). Classes of
states: transient states have steady-state probability 0 (slides 62 to 64).

**Mechanism 2: the M/M/1 queue.** rho = lambda/mu; p(n) = (1 - rho) rho^n if rho < 1; mean in system rho/(1 - rho); delay
W = 1/(mu - lambda) by Little's law; delay rises without bound as rho approaches 1 (slides 81 to 89). Multiple servers,
finite space, non-Poisson arrivals or non-exponential service: "closed formulas and approximations exist for some
cases" (slide 90).

**Mechanism 3: the hedging point, a policy against random failure.** Surplus x(t) (production minus demand),
dx/dt = u - d. Policy: if the machine is up, produce at full rate mu while x < Z, at demand rate d at x = Z, nothing
above Z; nothing while down. Steady state: f(x,0) = A e^{bx}, f(x,1) = A d/(mu - d) e^{bx}, a probability mass
P(Z,1) = A (d/p) e^{bZ} at the hedging point, P(Z,0) = 0, with b = r/d - p/(mu - d) (slides 100 to 122). Condition b > 0,
equivalently mu r/(r + p) > d: the average gain while up, (mu - d)/p, must exceed the average loss while down, d/r
(slides 124 to 127). "The probability distribution really depends on Z - x. If Z is changed, the distribution shifts
without changing its shape" (slide 128). The slides state the policy is optimal for a cost problem but do not show it
("Later we show", slide 100). Depends on: exponential up and down times; continuous material; constant demand.
Cannot: choose Z here (the slides leave it as the question "How do we choose Z?").

Place: slides as given in each mechanism; also the caution "prob(A|B) being large does not mean that B causes A"
(slide 17).

## D10. Sensitivity of an optimum to its constraints (Boyd and Vandenberghe, Convex Optimization, s.5.5.2 and 5.6)

Text: new `D-learning\D10-boyd-convex-optimization\bv_cvxbook.txt` lines 13909 to 13984 (s.5.5.2) and 14382 to 14635
(s.5.6 whole; book 1,886,704 bytes of text). Level: graduate textbook. Read: s.5.5.2 and s.5.6 whole; the rest of the
book not read (outside the gap).

**Mechanism: the optimal Lagrange multiplier of a constraint measures how much the best value depends on it.**
1. Steps and law. Perturb the problem: minimise f0(x) subject to f_i(x) <= u_i, h_i(x) = v_i; u_i > 0 loosens
   constraint i, u_i < 0 tightens it. p*(u, v) is the optimal value as a function of the perturbation (infinite if the
   perturbed problem is infeasible); for a convex problem p* is convex in (u, v). Global inequality (5.57), when strong
   duality holds and the dual optimum (lambda*, nu*) is attained (true for a convex problem meeting Slater's
   condition): p*(u, v) >= p*(0, 0) - lambda*^T u - nu*^T v. Readings: a large lambda*_i and a tightened constraint:
   the optimum "is guaranteed to increase greatly"; a small lambda*_i and a loosened constraint: the optimum "will not
   decrease too much". Local (5.58), if p* is differentiable at 0: lambda*_i = -dp*/du_i, nu*_i = -dp*/dv_i; the
   multipliers "are exactly the local sensitivities of the optimal value with respect to constraint perturbations",
   and then the reading is symmetric (tighten by small u_i: increase about -lambda*_i u_i; loosen: decrease about
   lambda*_i u_i). Complementary slackness (5.48): lambda*_i f_i(x*) = 0, so a constraint not active at the optimum
   (f_i(x*) < 0) has multiplier zero and "can be tightened or loosened a small amount without affecting the optimal
   value"; for an active one, lambda*_i "tells us how active the constraint is". Shadow price: with f_i a limit on a
   resource, lambda*_i is about the extra profit per unit of extra resource, "the natural or equilibrium price"; a firm
   would buy the resource below that price and sell above it.
2. Sizes: none measured; the law is exact under its conditions. Figure 5.10: one constraint, p*(u) convex, the line
   p*(0) - lambda* u a lower bound with slope -lambda* at u = 0.
3. Depends on: strong duality (zero duality gap) and an attained dual optimum; convexity for p* convex; for the local
   reading, differentiability of p* at the point.
4. Cannot, with the case. (5.57) is a lower bound only, "no upper bound": with a large lambda*_i, loosening the
   constraint a little is not guaranteed to lower the optimum much ("the inequality (5.57) is not useful" there); the
   global readings are not symmetric. Where p* is not differentiable the multiplier is not a derivative. Without strong
   duality (non-convex problems in general) none of the readings follows. The multiplier says nothing about large
   changes, which may change which constraints are active.
5. Place: s.5.5.2 (p.242 to 243, eq. 5.48); s.5.6.1 (p.249 to 250, eq. 5.56); s.5.6.2 (p.250 to 251, eq. 5.57, figure
   5.10); s.5.6.3 (p.251 to 253, eq. 5.58, "Shadow price interpretation").

## D9. Design fixation: what the field knows and how it measures it (Crilly and Cardoso, Design Studies 50, 2017)

Text: new `D-learning\D9-crilly-cardoso-fixation\crilly-cardoso-2017.txt` (120,923 bytes; CC BY). Level: review
article (report of a one-day workshop of about twenty researchers, Delft, 4 March 2016). Read: whole to the
references.

**Mechanism: restricted search of a design space caused by prior knowledge, and how the field detects it.**
1. What it is and the law as the field states it. Working definition: "design fixation is a state in which someone
   engaged in a design task undertakes a restricted exploration of the design space due to an unconscious bias
   resulting from prior experiences, knowledge or assumptions" (s.2.1). Origins: functional fixedness (Maier 1931,
   Duncker 1945) and the Einstellung effect, a mental set (Luchins 1942). The founding experiment (Jansson and Smith
   1991): students designing, for example, a car-mounted bicycle rack, some shown pictures of an existing solution
   with intentionally faulty features; the exposed group repeated those features, "even when participants received
   instructions to avoid repeating particular features" (p.2). Detection in experiments is almost always "the
   repetition of features from a prior solution"; whether the repetition was unintentional is "often not assessed"
   (s.2.4). Sources of the bias: prior solutions, prior interpretations of the problem and prior methods (s.2.1).
   Fixation can sit at the problem, goal, process or solution; at component or system level; in a person, a group or
   a community (s.2.5). Twenty related concepts are listed with a source each (confirmation bias, hill climbing and
   local optima, local search bias, premature commitment, satisfaction of search, sunk cost, priming, among them;
   s.2.3); the relations between them "have not been investigated".
2. Sizes: the review reports none of its own; the usual experiment is open-ended ideation, sketches, "often around an
   hour", students, researcher-rated outputs (s.2.7). Field cases are anecdotes: gas-turbine blades kept the geometry
   of steam-turbine blades, delaying better materials (French 1985); the Compact Disc held to the size of the LP record,
   so the project was briefly dropped (Barker 1994); "we know nothing about whether the accounts are accurate" (s.2.6).
3. Depends on (what the authors name as conditions): an example or precedent present; unawareness on the part of the
   designer; time and effort pressure ("cognitive economy"; s.2.1); a definition that fixes what counts as
   repetition. Mixed consequences are named: deep search of a narrow set may save time; feature reuse carries
   embedded knowledge and lowers the risk of change in aerospace, health care and pharmaceuticals (s.2.4).
   Persistence pathway against flexible pathway (Nijstad et al. 2010): systematic narrow search can precede creative
   ideas, "persistence (which might be mistaken for fixation) can be important" (s.2.4).
4. Cannot, with the case. The field cannot yet tell blind repetition from deliberate reuse ("Differentiation", s.2.4);
   has no standard metric ("How can researchers establish standardised fixation metrics?", s.2.7); has no robust
   control condition "in the absence of strong theory" (s.2.7); does not know "how to study fixation in the wild"
   (s.2.6); most studies are of early "ideation fixation" on physical products, so results may not carry to other
   stages, problem types or disciplines (s.2.2). Showing an example openly may tell participants the hypothesis
   (demand characteristics, s.2.7). Knowledge of fixation has had little application in tools or training (s.2.9). The
   review gives no method to tell a limit of the framing from a limit of the problem; it lists the questions only
   (inventory D10 stays open on this text's side).
5. Place: s.2.1 (definition, pp.5 to 7); s.2.2 (pp.7 to 9); s.2.3 (concept list and the "Fixation type Fx" template,
   pp.10 to 12); s.2.4 (good or bad, persistence, pp.12 to 15); s.2.5 (levels, pp.15 to 17); s.2.6 (in the wild,
   pp.17 to 19); s.2.7 (experimental method, pp.19 to 23); s.2.8 (other methods, pp.23 to 27); s.2.9 (application,
   pp.27 to 29).

## D7. Biases in cause and effect, in probabilities and in hindsight (Heuer, Psychology of Intelligence Analysis, ch. 11 to 13)

Text: old `D\text\heuer-pia.txt` lines 5561 to 7436 (book 455,530 bytes). Level: textbook (CIA Center for the Study
of Intelligence; the teaching text the bank already used for ch. 1 to 10 and 14). Read: ch. 11, 12 and 13 whole,
footnotes included.

**Mechanism 1: inference of cause by coherence of a story, and its biases (ch. 11).** Cause is inferred, never seen;
the scientist tests covariation over many cases and "seeks to disprove a hypothesis"; the historian (and the analyst)
observes one case and judges by coherence of a narrative, "a subjective concept" (pp.127 to 129). Biases named, each
with its case: a preference for causal over random explanations (London bomb hits were near random; Skinner's pigeons
"learned" a sequence with food given at random; psychologists explained deviations by cause, not sample variance;
pp.129 to 131); seeing centralised direction behind others' acts (p.131); similarity of cause and effect, "a big event
must have big results" (the Armada, p.133); internal against external attribution: others' acts put down to their
nature, one's own to the situation, because of the difference in information (pp.134 to 138); overestimating one's
own influence and one's importance as a target (pp.138 to 140). Illusory correlation: judging a relation needs all
four cells of a 2 x 2 table; nurses shown 100 cards: 18 of 19 saw a relation where there was none; of 86 subjects in
several runs "not a single one" showed an intuitive grasp of correlation; more than half used only the cell where both
were present (pp.141 to 143). High stakes and deception: 68 cases with both present, about 35 with high stakes and no
deception, the low-stakes cells cannot be filled, so the relation cannot be shown (pp.143 to 145). People remember
occurrences more than non-occurrences; contrary data are coded as error (Ross, p.146).

**Mechanism 2: rules of thumb for probability and their sizes (ch. 12).** Availability: probability judged by how
easily cases come to mind; building a detailed scenario for an unlikely event raises its judged probability (p.149).
Anchoring: estimates of the share of African UN members averaged 25 % from an anchor of 10 % and 45 % from 65 %
(p.150); ranges set by adjusting one best guess are too narrow: with 98 % ranges the true value fell outside 40 to 50 %
of the time (note 138, p.151); "awareness of the anchoring problem is not an adequate antidote"; Bayesian revision is
named as a formal way round (p.152). Verbal probability: "could be broken within a week" meant 30 % to its writer and
80 % to his co-author; 23 NATO officers spread widely on all phrases but "better than even" (pp.153 to 155); remedy: a
number or odds in parentheses; 5 % a month is 60 % a year (p.156). Scenarios: three events at 70 % give 34 %, four give
24 %; averaging gives 70 %; "the least probable event in a scenario sets the upper limit" (pp.156 to 157). Base rate:
a pilot right 80 % of the time names the fighter Cambodian where 85 % are Vietnamese: true chance 12/29, 41 %; the base
rate is used only when it is framed as a cause (pp.157 to 159); the planning fallacy (the book took twice as long as
planned, p.160).

**Mechanism 3: hindsight changes the judge, not only the judgment (ch. 13).** Outcome knowledge is assimilated at
once and the earlier state of mind cannot be rebuilt ("Once the bell has rung, it cannot be unrung", p.162). Sizes:
119 subjects predicted 15 outcomes each of two trips; after three to six months 84 % remembered higher probabilities
for events they believed had happened, and the bias grew with time (pp.164 to 165). About 320 people, 75 almanac
questions: those told the answers judged they would have known them on 19 of 25 and 20 of 25 items in two runs
(pp.165 to 166). Five groups of 20 per sub-experiment, 150-word cases with four outcomes: told outcome 1, its judged
probability went from 33.8 % to 57.2 %; outcome 2 from 21.3 % to 38.4 %; over six sub-experiments (2,188 estimates,
547 subjects) outcome knowledge "approximately doubles" the judged probability; the relevance given to each datum
changed with the outcome told; asked to answer as if they did not know, results were "little different" (pp.167 to
169). Briefed and told to compensate, subjects "could not do so" (p.170). Remedy proposed (untested): ask "If the
opposite outcome had occurred, would I have been surprised?" (p.171).

Depends on: the experiments' subjects were mostly students; experts showed the same pattern in similar tests
(p.169); Heuer's own replication with analysts was small and "not clear-cut" (p.170). Cannot: the text gives no
tested method that removes any of these biases; checking an analyst's calibration needs quantitative estimates and
an unambiguous outcome, "seldom met" (p.170). Place: ch. 11 pp.127 to 146, ch. 12 pp.147 to 160, ch. 13 pp.161 to 172.

## D8. Aesthetics, variety and the core of design (Ulrich, Design: Creation of Artifacts in Society, 2011, ch. 7 to 9)

Text: old `D\raw\ulrich-design-2012.pdf` (4,996,273 bytes; Creative Commons, whole chapters); text extracted with
pdftotext into the session scratchpad (chapters 7 to 9 about 70 KB), nothing written beside the PDF. Level: textbook
(Wharton and Penn engineering). Read: ch. 7, 8, 9 whole with their notes; the reference lists not read.

**Mechanism 1: aesthetic response as fast, involuntary, aggregate judgment that colours later analysis (ch. 7).**
Many psychological mechanisms act at once on sensory input and on symbols from memory; an overall preference forms
"within a fraction of a second" and may change as slower analysis runs for minutes (Exhibit 7-3). Five propositions,
stated as "yet to be validated empirically": first impressions matter and are "sticky" (the author links this to
confirmation bias, note 2); vestigial adaptations (gloss, cuteness); intuitive physics; aesthetic effort as an
honest signal of quality (a signal is honest when it gives more net benefit to the fitter signaller); symbols in social
systems. A test is proposed, not run: present appearance first or last and compare its weight on preference. On
search: "Design spaces are rugged, meaning that incremental iterative improvement of a design is unlikely to result
in finding a great solution. Better solutions are likely to be found in territory distant from the starting point";
hence "parallel exploration using divergent approaches", competitions and distinct methods (p.109). Cannot: no
prescription for making beautiful artifacts; heuristics (Alexander's pattern 159) are the only tool named.

**Mechanism 2: the level of variety set against its costs (ch. 8).** Three kinds of variety by the shape of the user's
value curve: fit (one sharp peak), taste (many peaks), quality (rising, at a falling rate). Seven motives (different
preferences, desire for change, sole source, price discrimination, niche saturation, avoiding price comparison, shelf
space: sales "remarkably proportional to the shelf space"). Two costs: reduced scale and the buyer's search cost.
Sizes (the author's own scooter, Exhibit 8-9): 25,000 decks over five years cost 737,000 dollars as one shape and
826,000 as two (tooling 40,000 against 70,000; unit 27 against 29 dollars). Exhibit 8-11 (illustrative): 1, 2, 5, 10
variants sell 25,000, 31,000, 34,000, 35,000 at average prices 150, 165, 170, 172; profit contribution 1.44, 2.16,
2.24, 2.15 million: the optimum is near five variants, and above two variants the process changes (each new die about
30,000 dollars against about 1,000 per variant for CNC machining at about 40 dollars a unit). Law: the level of variety
and the production technology must be chosen together; demand, cost and variety depend on each other, so the
practical method is to compare a few discrete scenarios. Limits named: counting end items misleads (nine cartons in
nine languages are not nine products); "the architecture of the product constrains the ways in which the product can
be changed", and a static optimum misses a change of architecture; firms that did well in bicycles made coherent
choices across variety, process and supply chain, with "no single dominant strategy" (Randall and Ulrich 2001).

**Mechanism 3: the core of design literacy (ch. 9).** Sense gap, define problem, explore alternatives, select plan;
"five whys" to set the level of abstraction; immersive study of users; exploration as search "to expose as many
diverse ways ... as possible"; iteration with early and frequent prototypes; likened to Shewhart's plan-do-check-act.
Cannot: the author states "There are few if any immutable and agreed-upon laws of design"; the list is a proposal.

Place: ch. 7 pp.97 to 110 (theory p.101, Exhibit 7-3 p.102, practical aesthetics p.109); ch. 8 pp.113 to 127 (types
p.115, motives p.116, costs p.119, Exhibits 8-9 p.122 and 8-11 p.125, designing variety p.124 to 126); ch. 9 pp.129 to 131.

## D6. Profit-maximising buffer design under a rate target and a waiting-time window (MIT 2.852 guest lectures a, b, c; Shi, PhD committee talk, 27 April 2010)

Texts: new `D-learning\D4-6-mit2852-shi_a\shi_a.txt`, `shi_b\shi_b.txt`, `shi_c\shi_c.txt` (26,533, 52,440 and 22,808
bytes; slides 1 to 21, 22 to 57, 58 to 79 of one 79-slide talk). Level: graduate course (guest lectures in the learning
bank's own course; the speaker's doctoral work under Gershwin). Read: all three whole. The Greek letters of the
formulas are lost in the text extraction; the symbols below follow the slides' own definitions (P production rate, P^
target, A profit per part, b_i space cost, c_i inventory cost, n-bar_i average inventory).

**Mechanism 1: a rate target turned into a price (Lagrange multiplier on the target).** Problem: maximise
J(N) = A P(N) - sum b_i N_i - sum c_i n-bar_i(N) over buffer sizes N, subject to P(N) >= P^ and N_i >= N_min (slide 23).
Steps: (1) solve the problem without the rate target (Schor's problem) by a gradient method (forward differences
g_i = (J(..N_i + dN_i..) - J(N))/dN_i, a line search along g, repeat until no gain; slide 20). (2) If its optimum meets
P^, done (case 1). (3) Otherwise (case 2) replace A by a larger A' and solve the unconstrained problem again; do a
one-dimensional search on A' > A until P(N*(A')) = P^ (slides 30, 44). Law (KKT proof, slides 34 to 43): with every
N_i above N_min their multipliers vanish; since N* does not maximise J without the target, the target's multiplier
mu_0 > 0, so by complementary slackness P(N*) = P^ exactly; the problem then equals the unconstrained one with
A' = A + mu_0. "Solving the constrained problem through our algorithm is essentially finding the unique Lagrange
multipliers" (slide 43): A' - A is the target's price. Existence rests on the Slater condition for convex inequalities
(slide 36). Worked picture (slide 33): A = 1500 gives an infeasible optimum; A' = 2500, 3500, then 4535.82 lands the
optimum on the boundary P = P^.

**Mechanism 2: a waiting-time window as a second priced constraint.** A part must not wait in buffer j longer than a
fixed time (a bake within two hours of a clean, else the lot is "sent back to be cleaned again"; contamination raises
yield loss; also food, chemical and steel production; slide 59). By Little's law the average wait is
n-bar_j / P, so the window becomes n-bar_j(N) <= W_j P(N) (slide 60). It bounds the average wait, not the longest; to
reach a confidence level the window is shrunk by a factor between 0 and 1 (slide 60). Five cases (slide 62): the two
constraints conflict (no solution); both active; only the rate active; only the window active; neither. Algorithm
(slide 72): check feasibility; solve with the rate target only and test the window; else solve with the window only
and test the rate; else solve with both, by searching two multipliers in
J-bar = (A + mu_0 W_j + mu_1) P(N) - sum b_i N_i - sum c_i n-bar_i - mu_0 n-bar_j (slide 71). The constraint
qualification is that the gradients of the window and the rate are linearly independent; the proof is promised "in
the future" (slide 69).

**Sizes, with their conditions (the slides' own tables; evaluation by decomposition; check by a search over the
surface P = P^).**
- 4-buffer line (5 machines, Gershwin 1987 deterministic model, repair probabilities .11, .12, .10, .09, .10 and failure probabilities .008, .01, .01, .01, .01; machine 4 the bottleneck; P^ = .88,
  A = 2500): buffers 28.86, 58.57, 92.91, 87.44 against surface search 28.85, 58.46, 92.98, 87.39; largest error 0.23 %
  (an average inventory); profit 1798.1 against 1798.2; 2.69 s (slide 48).
- 11-buffer line (12 machines, A = 6000, P^ = .88): errors up to 0.33 % in buffers and 0.31 % in inventories; profit
  4239.2 against 4239.3; 91.47 s (slides 50, 51). Buffers rise to 107 in the middle of the line and fall to about 48
  at the end.
- Tolio, Matta and Gershwin 2002 model (multiple failure modes; 4 machines, P^ = .87, A = 2000): errors up to 0.52 %,
  profit equal (1610.3) (slide 52). Levantesi, Matta and Tolio 2003 continuous model (different speeds): errors up to
  0.66 %, profit 1589.7 against 1590.0 (slide 53).
- Speed: identical machines (p = .01, r = .1, P^ = .88, A = 500 k for length k): computer time rises from seconds at 4
  machines to about 10 minutes at 30 (slide 55, a curve).
- Reliability: 739 random 4-machine lines; 98.92 % have a largest error below 6 %, 83.90 % below 2 % (slides 56, 57).
- Time window (6 machines, P^ = .83, window 7 on buffer 3, A = 3000): the window holds at its bound (7.09 against
  7.00 by surface search, 1.26 %); errors up to 1.57 %; profit 2336.8 against 2336.3 (slide 73).
- Five-case example (3 machines): P^ = .89 with window 2 has no solution; P^ = .88 with window 7 has both active;
  window 15 leaves the window slack; P^ = .86 with window 6.5 has only the window active; window 15 neither (slides 63
  to 68).

**Depends on.** Process and machines already chosen; deterministic equal processing times (or the continuous model);
P(N) monotone and concave, N continuous, P and n-bar continuously differentiable (taken from Schor 1995, Gershwin and
Schor 2000; slide 18); decomposition as a "good approximation" of P for lines over two machines (no analytical
solution beyond two machines; exact numerical solution impractical for the state space; slide 12); every buffer
above its minimum.

**Cannot, with the case.** Simulation as evaluator is called slow and statistical, integer programming slow and
inaccurate (slide 16; cited, not measured here). The window constraint holds the average wait, not each part's. The
linear independence of the two constraints is argued, not proved. Quality control is left open: buffers delay the
inspection of bad parts, and "an increase of buffer size could either increase or decrease the production rate"
(Kim and Gershwin 2005, slide 77). Fixed set-up cost of a buffer (a jump at N_min) is outside the method (slide 78).
Loops (pallets, CONWIP, kanban, a fixed count of items in the loop) were work in progress: single-loop evaluation
(Gershwin and Werner 2005), multiple loops (Zhang 2006), concavity in N and the loop population assumed (slides 75,
76).

**Place.** Shi a slides 3 to 21 (problem, assumptions, gradient method); Shi b slides 22 to 57 (case 1 and 2, KKT proof
34 to 43, results 45 to 57); Shi c slides 58 to 79 (window, five cases, algorithm 69 to 72, results 73, open topics 75
to 78).

## D15 (a). Fundamental limits of feedback (Åström and Murray, Feedback Systems, 2nd ed., ch. 14)

Text: new `D-learning\D15-astrom-murray-fbs\fbs-limits_24Jul2020.txt` (98,823 bytes; electronic edition v3.1.5 of
24 July 2020, the authors' free chapter). Level: university textbook. Read: whole, the fifteen exercises included.
Greek letters are lost in the extraction (omega, phi, tau and others); the symbols below follow the book's names.

**Mechanism 1: what the plant's own structure forbids, fixed early in design (s.14.1).** A design's freedom runs from
"a process with given sensors and actuators" (limited) to sensors, actuators and controller "designed simultaneously"
(significant). Law: poles are the plant's modes and are moved only by feedback or by redesign of the process; zeros
"depend on how the sensors and actuators are connected" and can be moved by moving or adding sensors and actuators.
Strong stabilizability (stabilizing with a stable controller) holds if and only if d(z_k) has the same sign at every
right-half-plane zero (Theorem 14.1), equivalently an even number of real poles between every pair of real zeros in
Re s >= 0 (Theorem 14.2); one unstable pole p above one zero z needs an unstable controller. Worked case: vehicle
steering has a right-half-plane zero when driven backwards; measuring the position at the rear axle (a = 0) removes
the zero; a calibration error leaves only a "fast" zero of minor effect (Example 14.1). Time delays act like
right-half-plane zeros (Padé: a zero at 2/tau) but "cannot generally be avoided by choice of sensor or actuator
location" and must be avoided "by proper design of the system's computing and communications architecture".

**Mechanism 2: the conservation law of sensitivity (Bode's integral, s.14.2).** For an internally stable loop with
sL(s) -> 0, the integral over frequency of log|S(i omega)| equals pi times the sum of the right-half-plane poles of L
(Theorem 14.3, eq. 14.5); with no such poles it is zero. Lowering sensitivity at some frequencies raises it at others
("the waterbed effect"); unstable plants have larger total sensitivity. The assumption sL -> 0 is essential: without
it sensitivity can be made arbitrarily small (Exercise 14.2). The same law for the complementary sensitivity sums
1/z over right-half-plane zeros: slow zeros are worse than fast, fast poles worse than slow (eq. 14.6). Sizes: X-29
aircraft, unstable pole p = 6 rad/s, zero z = 26 rad/s, actuator bandwidth 40 rad/s, desired loop bandwidth 3 rad/s:
with the sensitivity shaped as 1/Ms below omega_1, Ms up to omega_a and 1 above, the integral gives Ms = e^((pi p + omega_1)/omega_a) = 1.75, giving a phase margin near 33 degrees
against the 45 required: the requirement "may not be achievable" (Example 14.2, from Stein's Bode lecture).

**Mechanism 3: bounds on the crossover frequency from the non-minimum-phase part (s.14.3).** Factor P = P_mp P_ap
with |P_ap| = 1. With phase margin phi_m and gain-curve slope n_gc at crossover, the admissible phase lag of the
all-pass part is phi_ap <= pi - phi_m + n_gc pi/2 (Theorem 14.4). Sizes: phi_m 60 degrees with n_gc = -1 allows 30
degrees; 45 degrees with n_gc = -1/2 allows 90 degrees. A zero z gives omega_gc <= z tan(phi_ap/2), about 0.6 z
(Example 14.3); a pole p gives omega_gc >= p / tan(phi_ap/2), about 1.7 p (Example 14.4); a delay tau gives
omega_gc tau <= phi_ap. A pole-zero pair needs z/p above about 6 for a lag under 90 degrees (Example 14.5); a pole and
a delay cannot be stabilised by a stable minimum-phase controller if p tau >= 2 (Example 14.6). Balance system
measured at the cart: p = 2.68, z = 2.09, ratio 1.28, phase lag 166 degrees, "impossible to obtain a reasonable phase
margin"; measuring a point up the pendulum removes the zero and leaves omega_gc >= 6.48 rad/s (Example 14.7). Zeros
of this kind come from physics: water turbines, drum level ("shrink and swell"), and "product development projects
where the cost initially increases during the development phase" (p.14-12).

**Mechanism 4: limits from the maximum modulus principle (s.14.4).** An analytic function takes its largest
magnitude on the boundary; S(z) = 1 at every right-half-plane zero and T(p) = 1 at every unstable pole. With the
requirement |S| <= |Ms s/(s + a)|: a <= z(Ms - 1) and omega_sc <= z sqrt((Ms - 1)/(Ms + 1)) (eq. 14.20); complex zeros
eq. 14.21; with several zeros the smallest bound holds. For poles and zeros together Ms >= max_k |d(-z_k)/d(z_k)|
(14.24); one pair: Ms >= |z + p|/|z - p|, so z/p must exceed (Ms + 1)/(Ms - 1) or lie below (Ms - 1)/(Ms + 1):
2 or 0.5 for Ms = 3, 6 or 1/6 for Ms = 1.4 (14.26). Rear-wheel-steered bicycle: unstable pole g/h fixed, zero v0/a
rising with speed; with Ms = 2 one design needs at least 9.4 m/s (34 km/h) and was "unrideable", the other 1.2 m/s
(3.8 km/h) and was ridden (Example 14.10). Table 14.1 lists every bound.

**Mechanism 5: design rules for robust pole placement (s.14.5).** Placing closed-loop poles without regard to the
plant's poles and zeros can give a stable but fragile loop. Cases: a PI loop with closed-loop poles 0.05 and 0.2 slower
than a process pole at 1 gives a sensitivity peak of about 10 (Example 14.11); vehicle steering with fast observer
poles (omega_c 10, omega_o 20) gives phase margin 7 degrees, gain margin 1.08 (unstable at +8 % gain), Ms = 13,
Mt = 12; placing a closed-loop pole at the slow process zero (s = -2) gives Ms = 1.34, Mt = 1.41 and raises the
controller's low-frequency gain from 6.0 to 255 (Example 14.12). Rules: slow stable process zeros are matched by slow
closed-loop poles; fast stable process poles by fast closed-loop poles; slow unstable zeros and fast unstable poles
"impose severe limits" that no cancellation removes. "It is essential to evaluate the closed loop system carefully
... seemingly reasonable design methods do not necessarily give robust closed loop systems" (p.14-24). The authors
note the rules "are not widely known" (s.14.7).

**Mechanism 6: large-signal and small-signal limits (s.14.6).** Actuation limits bound speed: a ferry grounded at
Umeå in 2004 under wind forces of 600 kN and more, against propellers and rudder far weaker and a tug of 260 kN that
"could not have helped". Minimum-time transition of a voice-coil servo: t = 2 sqrt(l/a_max) if l <= v_max^2/a_max,
else l/v_max + v_max/a_max (eq. 14.33); with a_max 500 m/s^2 and v_max 2 m/s the drive saturates at 5 ms. Saturation
in the loop: stable by the circle criterion if Re H > -1. Noise limits the high-frequency gain and so the bandwidth
(PI control of an integrator with noise of standard deviation 0.01 and a permitted control variation of 2: bandwidth
at most 283, Exercise 14.15); quantization acts as noise of variance delta^2/12. Coulomb friction on a balanced cart
gives a limit cycle: simulation 37 s period, 0.52 m/s amplitude; the describing function predicts 30 s and 0.43 m/s
because it assumes a sinusoid (Example 14.14).

**Depends on.** Linear time-invariant models (s.14.1 to 14.5); internal stability; a controller with no
right-half-plane poles or zeros for Theorem 14.4; sL(s) -> 0 for Bode's integral; the describing function is "only an
approximation" (s.14.6).

**Cannot, with the case.** The bounds say what no controller can do; they do not give the controller. Processes with
p > z can still be controlled robustly, "though it requires more clever design techniques" (p.14-20), so a bound from
one pair is not the whole story. Exact cancellation of poles and zeros "may lead to undesirable dynamics or lack of
robustness (if there are model uncertainties)" (p.14-25). The describing function's period and amplitude are off by
about a fifth in the friction case. Nonlinear limits are treated "primarily through examples".

**Place.** Ch. 14, pp. 14-1 to 14-34: s.14.1 (Theorems 14.1, 14.2; Example 14.1), s.14.2 (Theorem 14.3; Example 14.2;
Figure 14.2), s.14.3 (Theorem 14.4; Examples 14.3 to 14.7; Figure 14.6), s.14.4 (Theorem 14.5; Examples 14.8 to 14.10;
Table 14.1), s.14.5 (Examples 14.11, 14.12; rules p.14-25), s.14.6 (Examples 14.13, 14.14), exercises 14.1 to 14.15.

## D15 (b). Robust performance: describing what is not known, and how far a design survives it (Åström and Murray, Feedback Systems, 2nd ed., ch. 13)

Text: new `D-learning\D15-astrom-murray-fbs\fbs-robperf_24Jul2020.txt` (91,840 bytes; electronic edition v3.1.5).
Level: university textbook. Read: whole, the thirteen exercises included. Greek letters lost in extraction.

**Mechanism 1: two kinds of not knowing (s.13.1).** Parametric uncertainty is checked by sweeping the parameters:
cruise control designed at 1600 kg, fourth gear, 20 m/s (kp 0.5, ki 0.1), run over 1600 to 2000 kg, gears 3 to 5,
10 to 40 m/s on a 4 % hill: largest speed error 0.5 to 1.2 m/s, settling about 15 s, all well damped; "a design based
on a simple nominal model will give satisfactory control" (Example 13.1). Unmodeled dynamics (engine combustion,
computer delays) are not swept; they are bounded: the nominal model is augmented by an unknown block bounded in gain,
as an additive (P + Delta), multiplicative (P(1 + delta)) or feedback (P/(1 + delta_fb P)) perturbation; "robustly
stable" means stable for every perturbation within the bound. A bounded transfer function can stand for things of
infinite dimension, such as a delay of unknown but bounded length.

**Mechanism 2: closeness is judged in closed loop, not open loop (s.13.1).** Open-loop step responses can be near
identical while the closed loops differ (k/(s + 1) against k/((s + 1)(sT + 1)^2) with k 100, T 0.025: one stable, one
unstable; Example 13.2), and the reverse (k/(s + 1) against k/(s - 1): close in closed loop for large k; Example
13.3); similar Bode and Nyquist plots can still give one stable and one unstable loop if a winding-number condition
differs (Example 13.4). The Vinnicombe (nu-gap) metric: the largest chordal distance between the two frequency
responses projected on the Riemann sphere, if a winding-number condition holds, else 1 (Definition 13.1). Sizes: 0.89
for Example 13.2's pair (near the maximum 1); 2k/(1 + k^2), 0.02 for k = 100, for Example 13.3's pair.

**Mechanism 3: how large a perturbation a loop survives (s.13.2).** The Nyquist curve stays clear of -1 while
|Delta C| < |1 + L|, i.e. |delta(i omega)| < 1/|T(i omega)| at every frequency (eq. 13.10); conservatively |delta| <
1/Mt (13.11). Large errors are allowed where T is small (low and high frequencies), small ones near crossover: "a
simple model that describes the process dynamics well around the crossover frequency is often sufficient for
design", except for systems with many resonant peaks. Sizes: reasonable Mt 1.2 to 2; Mt = 2 permits gain changes of
50 % or phase changes of 30 degrees (Exercise 13.7); cruise control Mt = 1.17 at 0.26 rad/s gives |delta| < 0.86,
and |delta| < 3.8 at 5 rad/s (Example 13.7). Table 13.1: additive needs ||CS|| < 1/||Delta||, multiplicative ||T|| <
1/||delta||, feedback ||PS|| < 1/||delta_fb|| (small gain theorem). Sector-bounded nonlinearity: with Ms = Mt = 1.4
gains from 0.3 to 3.5 are tolerated, with 2 from 0.5 to 2 (Example 13.8). Bode's ideal loop L = k s^-n gives phase
margin 90(2 - n) degrees for every gain k (Example 13.9). Youla parameterization lists every stabilising controller
through one stable free function Q, in which the four closed-loop functions are affine (eqs 13.14 to 13.17).

**Mechanism 4: how errors in the model reach the performance (s.13.3).** Relative change of the closed-loop response
to load, dGyv/Gyv = S dP/P; to reference, dGyr/Gyr = S dP/P; of the noise-to-control path, dGuw/Guw = -T dP/P (eqs
13.19, 13.21, 13.23): "the relative error in the closed loop transfer function is small when the sensitivity is
small". Low-frequency load rejection is measured by the integral gain (Gyv about s/ki). Conditions: small and stable
perturbations; the bound is conservative.

**Mechanism 5: trade-offs and design methods (s.13.4).** At least six transfer functions must be specified; "the
requirements are mutually conflicting". Nanopositioner: cancelling the resonant pole raises the crossover from 0.01
to 0.5 but leaves load disturbances at resonance unattenuated (visible in PS, hidden in S); a filter time Tf = 0.2/ki
cuts noise "dramatically" at a marginal sensitivity cost; active damping attenuates load over all frequencies at the
price of controller gains |CS| of 19, 103, 434 for the three pole sizes (Example 13.11). LQR state feedback has at
least 60 degrees phase margin and infinite gain margin, but "the nice robustness properties of state feedback are
unfortunately lost when the observer is added" (Doyle 1978). H-infinity: minimise the largest singular value of the
matrix of the four closed-loop functions; the generalised margin m gives, by Vinnicombe's theorem, stability for
every plant within nu-gap distance m (Theorem 13.1); m = 1/3, 1/2, 2/3 give gain margins at least 2, 3, 5 and phase
margins at least 39, 60, 84 degrees (eqs 13.37, 13.38). Weights W move the balance between load and noise without
changing S and T. Robust design methods with guarantees "did not appear until the late 1980s"; robustness had been
"de-emphasized in the euphoria" of optimisation-based design until output feedback was shown fragile (s.13.5).

**Depends on.** Linear models; perturbations stable and (for s.13.3) small; the winding-number conditions.

**Cannot, with the case.** "There is a limit to what can be achieved by robust design": when process variations are
too large no linear controller is both robust and good. Then: gain scheduling on a measured variable correlated with
the variation (gear and speed; Mach number and dynamic pressure), with the "bumpless transfer" problem at switches;
or automatic tuning (needs constant parameters) and adaptive control (measures the dynamics online) (p.13-27). The
ideal delay compensator is unstable for arbitrarily small changes in the delay (Exercise 13.10). The bounds are
conservative: perturbations away from -1 could be larger.

**Place.** Ch. 13, pp. 13-1 to 13-30: s.13.1 (Examples 13.1 to 13.6; Definition 13.1), s.13.2 (eqs 13.9 to 13.17;
Table 13.1; Examples 13.7 to 13.9), s.13.3 (eqs 13.18 to 13.23; Example 13.10), s.13.4 (Example 13.11; QFT, LQG,
H-infinity, Theorem 13.1, weighting, limits of robust design), s.13.5, exercises 13.1 to 13.13.

## D17. Small pages on disk, never read before: the Biomimicry design spiral (process, define, emulate), Azure's pipes-and-filters and bulkhead patterns, Google's three-stage recommender, Gregg's USE method

Texts: old `D\text\biomimicry-process.txt`, `biomimicry-define.txt`, `biomimicry-emulate.txt` (2,973, 6,269, 3,973
bytes); `azure-pipes-filters.txt` (15,870; page dated 2026-11-17), `azure-bulkhead.txt` (9,696; 2026-03-19);
`google-recsys-overview.txt` (3,632; 2025-08-25); `gregg-use.txt` (23,659; last updated 24 August 2017). Level:
teaching (practitioners' method pages and pattern pages of their makers; the recommender page is a course page of
Google's machine-learning courses). Read: all seven whole. No measurement of any of them is reported in the pages
beyond the sizes given below.

**Mechanism 1: the Biomimicry Design Spiral (Biomimicry Institute toolbox).** Six steps: Define (the impact wanted,
criteria and constraints of success), Biologize (reframe the functions and context in biological terms), Discover
(organisms and ecosystems that meet the same functions and context), Abstract (restate the mechanisms that make them
work "in non-biological terms, as design strategies"), Emulate (patterns among the strategies; design concepts),
Evaluate (against criteria, constraints, Earth's systems, technical and business feasibility; "refine and revisit
previous steps as needed"). The steps are sequential "as a starting point"; teams move back and forth, which "is good
practice as each step tends to reveal new information that may inform or challenge assumptions made in previous
steps". Define: the goal is "not to decide what you will make ... but to understand what your design needs to do, for
whom, and in what context"; state the challenge as a "How might we ...?" question; a good question is "neither too
broad nor too narrow": "How might we end hunger?" too broad; "... connect institutional food surpluses to those in
need?" right; "... design an app to help food pantries get more donations?" too narrow because it "presupposes too
many details about the solution". Context gives constraints, but "applying too many constraints before beginning ...
can limit the number and variety of potential solutions"; take a systems view (boundaries, connections, leverage
points). Emulate: more than "rote copying", it seeks a "recipe" or "blueprint"; sort the strategies by context,
constraints or key mechanism, revisit the design question with each, "explore lots of ideas", and "let go of any
preconceived notions". Cannot: the pages give worksheets and advice, no measured outcome and no rule for when a
strategy has been abstracted correctly.

**Mechanism 2: pipes and filters (Azure Architecture Center).** Split a processing sequence into filters, one task
each, joined by pipes; filters "typically stateless"; a filter's contract covers the data it accepts and produces
"and any changes it makes to other systems"; "matching data schemas alone don't make steps interchangeable":
reordering must keep data dependencies and business rules ("publishing data before validating it can expose invalid
data"). Law of rate: "The filter, pipe, or shared resource with the lowest capacity limits that rate"; latency is
processing plus waiting plus transfer at each step; more instances help only "if the work can be shared and the rest
of the system can handle the extra load". Streaming: the next filter may start on partial output. Failure: undo by
compensating actions recorded step by step (not one transaction); retries with delay and a limit; set aside messages
that still fail so other work continues; a tracking identifier per item through every filter's log.
Repeated delivery: a filter may emit its result and fail before reporting completion, so every filter must be
idempotent ("retrying an image-watermarking step shouldn't add another watermark"); queue duplicate detection does
not remove this need. Backpressure: queues absorb bursts, but if arrivals stay above a filter's rate its queue grows;
producers must slow or pause. Parallel instances and retries reorder messages; where order matters, group by a
business key. Context: each filter must receive enough context; filters that load external state each time pay that
cost at every step. Not suitable for synchronous request-response, for a single atomic transaction across filters, or
where passing or reloading the context costs too much. The page's own demonstration "doesn't implement retry-safe
processing".

**Mechanism 3: bulkheads (Azure Architecture Center).** Partition service instances, or a consumer's resources (a
connection pool per called service), so that exhaustion or failure in one partition does not spread: an unresponsive
service holds the caller's connections until the pool is exhausted and the caller can then reach no service at all;
one client's flood can starve the other consumers. Partitions follow business and technical requirements (bounded
contexts); granularity is chosen (one tenant per partition or several); each partition's performance is monitored;
combine with retry, circuit breaker, throttling. Example size: a pod with requests 64 MiB and 250 millicores, limits
128 MiB and 1 core. Cost: "less efficient use of resources" and added complexity; the page names these as the cases
where the pattern is not suitable.

**Mechanism 4: three-stage recommendation (Google ML course page).** Candidate generation cuts a huge corpus to a
small subset quickly (YouTube: "billions of videos down to hundreds or thousands"; several generators may each
nominate a subset); scoring ranks the candidates with "a more precise model" to pick about ten; re-ranking applies
further constraints (remove items the user disliked, boost fresh content, diversity, fairness). The page gives the
structure only; models are in later pages not on disk.

**Mechanism 5: the USE method (Gregg).** "For every resource, check utilization, saturation, and errors", early in a
performance investigation. Definitions: utilization, the average time busy; saturation, extra work it cannot service,
"often queued"; errors, counts. It "begins by posing questions, and then seeks answers, instead of beginning with given
metrics (partial answers)"; the list of resources (or a functional block diagram annotated with each bus's maximum
bandwidth, which can show bottlenecks "before a single measurement has been taken") makes the questions complete;
metrics that cannot be read are written "?", turning unknown unknowns into known unknowns. Sizes and rules: about
thirty metrics for a server; the author finds it solves "about 80% of server issues with 5% of the effort"; latency
methods (Method R) "can approach finding 100%" at much greater time. Averages hide bursts: CPU never above 80 % in
five-minute averages while at 100 % for seconds at a time. Utilization above about 70 % begins to matter (bursts hidden;
non-preemptible resources such as disks queue); any non-zero saturation can be a problem; non-zero errors, worth
investigating, especially retried failures. The negative case (low, none, none) narrows the search. Software
resources (locks, thread pools, process and descriptor limits) can be treated the same way. Applied to the Apollo
Lunar Module computer: utilization as cycles not in the dummy job over 2.048 MHz; saturation as the seven core sets;
when exhausted the 1202 alarm; 1203 for an overfull waitlist; the rendezvous radar interrupting the computer during
descent as unnecessary work. The Tools method (list tools, then metrics) gives an incomplete view without the user
knowing it. Cannot: finds only bottlenecks and errors; "the first one you find may be a problem but not the problem";
caches are left out (they improve under load).

**Place.** Biomimicry toolbox pages "The Biomimicry Process", "Define the Challenge", "Emulate Nature's Lessons" (whole);
Azure "Pipes and Filters pattern" (solution, issues and considerations, when to use) and "Bulkhead pattern" (solution,
problems and considerations, when to use); Google "Recommendation systems overview"; Gregg "The USE Method" (summary,
low utilization, resource list, metrics, interpretations, strategy, Apollo, other methodologies).
