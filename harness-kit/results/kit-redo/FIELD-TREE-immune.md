# The immune repertoire: account for the redo round (reader of 2026-12-08, Fable, high)

In the field's own terms only; nothing carried over to software. No laboratory procedure is recorded. The base is
the round-2 field file `research-tree/build/units/context-tree-2/FIELD-IMMUNE.md` (IM1-IM15), read in full before
this was written, with its passages file. This account adds what four texts read in this round hold and gives the
sizes and conditions for the round-2 mechanisms (lost items IM-1 and IM-3 closed; IM-6 and IM-R in part). The
entries with exact places are in `SOURCES-INDEX-TREE-B.md`.

| short name | text | read here | entries |
|---|---|---|---|
| F4 | Frank 2002, *Immunology and Evolution of Infectious Disease*, chapter 4 "Specificity and Cross-Reactivity" (`tree/immune/frank2002-book`) | whole chapter | FR4-1 to FR4-12 |
| F6 | the same book, chapter 6 "Immunodominance within Hosts" (6.3 is original antigenic sin) | whole chapter | FR6-1 to FR6-14 |
| M15 | Mayer, Balasubramanian, Mora, Walczak 2015, "How a well-adapted immune system is organized", the arXiv version (`mayer2015-arxiv`) | appendices A to G, table II, captions of figures 6-10; main text not opened again | MY-A to MY-G |
| M19 | Mayer, Balasubramanian, Walczak, Mora 2019, "How a well-adapting immune system remembers" (`mayer2019-pnas`) | whole main text; its supporting appendix is not on disk | MN-1 to MN-8 |

**How each size below is known.** "read here" = read in one of the four texts in this round, at the entry given.
"round 2" = a figure the round-2 file quotes from its own texts; not opened again here. F4 and F6 are a 2002
monograph: their figures are measurements quoted from the literature up to 2001, often one study each, and the
author marks many as tentative. M15 and M19 are models: their figures are derived or simulated, except where M19
sets a formula against two published measurements.

## 1. Mechanisms, with law, sizes, dependencies and limits

**IR-A. A match rests on a few positions; breadth and strength are separate, and breadth depends on the
conditions.** Of about 15 amino acids in contact on each side about 5 carry the binding; one substitution among
them cuts binding by 10^2 to 10^3, among the other ten by up to 10 (F4: FR4-1). The relation between receptors and
targets is many to many in four stated ways (FR4-2). How many targets a receptor is seen to bind depends on its
strength *and* on how demanding the conditions are: under demanding conditions a weak binder is the more selective
one, and the order can reverse (FR4-6, figure 4.1). *Law (count):* the share of receptors answering one target
equals the share of targets one receptor binds, F(p) = P(t)/N; with N = 5 x 10^9 presentable nine-long pieces and
F(p) about 10^-4, one T cell receptor binds about 5 x 10^5 pieces, and still binds a second random piece with
chance 10^-4 (FR4-10). *Cannot:* be predicted from structure (FR4-1; the best statistical prediction of the
presenting step was "above 70 %" in 2002, FR4-9).

**IR-B. Two layers: a standing broad weak one and a narrow strong one made on demand.** Unmatured antibodies bind
"almost any" target weakly (86 % of one person's unmatured clones bound a virus protein that person had never
met; 21 to 28 % of adult B cells bound each of two test proteins, 49 to 54 % in newborns) and lowered pathogen
levels early in infection by 10 to 100 times in mice; matured ones are rigid and narrow (one case: 30,000 times
the affinity through nine substitutions) (FR4-4, FR4-5). The first response to a 100-long chain covered all of it;
the matured response four weeks later one site (FR6-1). *Limit:* the value of the broad layer is disputed between
two studies (FR4-5).

**IR-C. Narrowing is decided by competition for a scarce confirming signal, inside a window of strength.** A B
cell expands only with help from a T cell that recognises a different site on the same molecule (FR6-2). Helper
cells are the limiting resource early; with fewer of them the broad response occurs and the narrow one does not
(FR6-4). *The window:* too weak loses the competition for help (the winner had 8 to 60 times the affinity of its
neighbours; one substitution in its four-amino-acid site passed dominance to a neighbour); too strong, and the
antibodies already secreted take the target away from the cells that make them, which then stop being stimulated
(FR6-3). *Two stages, two quantities:* equilibrium strength decides the first stage, rate of capture the second
(on-rates 14 to 50 times higher for the form matured against, equilibrium binding unchanged) (FR6-5, FR4-7).
*Depends on:* one model system for most of it.

**IR-D. Dominance among answers: who starts first, and the winner starves the rest through the shared target.**
Clones double every 6 to 8 hours, so a day's lead is 8 to 16 times; the dominant clones were not the commonest
beforehand and did not divide faster (FR6-6). The dominant response brings the target down below the level the
weaker-stimulated lineages need: suppression is indirect, by way of the target, and both sites are answered when
the dominant one is absent or when two strains are present together (FR6-7). *Law (Nowak):* each lineage grows with
the abundance of what it matches and dies at its own rate; the best-matched one settles the target at the level
where it just holds itself, and all others decline. The order is a hierarchy that prior exposure can reverse
(FR6-8). Only about 1 piece in 2,000 of a foreign protein raises a dominant response (1/5 x 1/200 x 1/2; "very
rough") (FR4-9). *Cannot be said:* whether dominance comes from more cells or an earlier start in general ("the
available data cannot distinguish", FR6-9).

**IR-E. The order of exposure fixes what is answered (original antigenic sin), in three patterns.** (a) The
second, similar variant calls up the response to the first, which fits the first better. (b) A variant that raises
no response when met first is answered only through memory of an earlier cross-reacting one. (c) With two sites,
a strong remembered response to the unchanged site suppresses the response to the changed one (FR6-12). *How memory
holds back fresh cells:* "it is not known". Two candidates: memory keeps the target below the fresh cells'
threshold; or the antibody already bound to a target represses a naive cell that binds it and does not repress a
memory cell (FR6-13). A near-copy of a target can also switch off the response to the original (FR6-11).

**IR-F. The best allocation, derived: equal marginal saving across kept types.** Waiting for first recognition is
exponential in the coverage of the target (MY-A); the cost is convex in the repertoire, so one global optimum
(MY-B); at the optimum every kept receptor type has the same marginal saving and every absent type a smaller one
(MY-D1). Without cross-reactivity the share goes as frequency^(1/(1+alpha)) for harm growing as (encounters)^alpha:
the square root at alpha = 1; for harm that saturates or starts late, rare targets get nothing (MY-C, MY-D2). With
cross-reactivity it is the *coverage* that follows that formula; the repertoire is the coverage with the match
function undone, which forces most types to zero: a spiky repertoire with peaks about one match-width apart
(MY-D3, MY-D5). *Gaussian case:* repertoire variance = (1+alpha) x (demand width)^2 - (match width)^2; past the
critical match width sigma_c = demand width x sqrt(1+alpha) one single type is optimal, and at equal total
recognition the cost is flat below sigma_c and rises above it (MY-D4). *Depends on:* a fixed demand; no forbidden
set; independent encounters.

**IR-G. Competition reaches that allocation, on one condition.** Growth in proportion to stimulation, a death
rate, and stimulation from a target that falls with its coverage: the stable state is the optimum if and only if
that fall matches the marginal saving in cost (A = -c x F-bar'; MY-F). For power-law harm the cost falls
monotonically from any start (MY-G). *Not shown:* that the body's stimulation has that form; how long it takes.

**IR-H. In a changing world: count, discount, and grow less the more is already there.** Each encounter adds a
fixed increment to the matching clone, not a fixed factor; counts relax toward the inherited prior (MN-2). The fold
change on a hit is (1 + kappa / coverage^(1+alpha))^(1/(1+alpha)): large on a first hit (observed 100 to 1,000
times), none at high coverage; fitted to booster data where a constant factor fails (MN-5). Constant-factor growth
lets recurrent targets take over the repertoire, and a cap does not cure it; given negative feedback the exact
size of the update matters little (MN-6). *Forgetting:* discount on tau_mem = (environment's time scale) x
|prior| / (count - 1): shorter the more has been learned; need not be finely tuned; irrelevant early in life
(MN-4). *When memory pays:* only if few targets are present at a time; the cost halves when encounters equal the
number of targets present (lambda x t = K x theta) (MN-3). *Locality:* changing only the clones that match the met
target above a threshold comes within 1 % of the best global update; the best update excludes near neighbours of a
kept clone unless demand is expected to be smooth (MN-7). *Depends on:* an environment that does not react to the
repertoire; instant updates; a neutral model of change.

## 2. Round-2 mechanisms with their sizes and conditions

| round-2 | sizes | conditions | place and how known |
|---|---|---|---|
| IM1 one entry for many keys; likeness not one number | 2 x 10^14 peptides against 10^12 cells (human), 10^8 (mouse); random pair binds at about 10^-5; 25-35 % of variation is interaction between positions (round 2). Read here: 20^9 = 5.12 x 10^11 nine-long pieces, 5 x 10^9 presentable; one T cell receptor binds about 5 x 10^5 (range 10^4 to 10^7), second random piece at 10^-4; one piece stimulates 15 to 30 clones (one case); 5 of 15 contact positions carry the binding, one substitution = 10^2 to 10^3 in binding; 115 antibody sites on a 51-amino-acid protein | F(p) about 10^-4 measured for three viral pieces in mice; presenting step passes 1/200 per molecule, 3 % for six kinds | round 2 (its IM1); read here F4: FR4-1, FR4-2, FR4-9, FR4-10 |
| IM2 allocation of a fixed budget; flatter than demand | share as frequency^(1/(1+alpha)), square root at alpha = 1; zero share below a cut-off for saturating or late-starting harm; first recognition exponential with mean 1/coverage; observed midlife memory share of about 50 % "suggests" alpha about 0.5 | fixed demand, fixed total, no cross-reactivity for the closed formula; harm never falling with waiting; alpha is the ratio of two growth exponents, not measured | read here M15: MY-A to MY-D2; M19: MN-5, MN-6 |
| IM3 sparse tiling; width set by what must not be matched | repertoire variance (1+alpha) sigma_Q^2 - sigma^2; single type past sigma_c = sigma_Q sqrt(1+alpha); cost flat below sigma_c, rising above; peaks spaced by about one match width; peaked for exponential, Gaussian and flat-topped match functions, in one and two dimensions, with correlated demand. Round 2: 1/n match chance per forbidden item, 37 % survive the screen (seen 25-45 %) | translation-invariant matching in a continuous space; test demand log-normal, coefficient of variation 0.25; the model has no forbidden set, so the second half of IM3 rests on round 2's texts alone | read here M15: MY-D3 to MY-D5; M19: MN-7; round 2 (its IM3) |
| IM4 no planner needed | stable state of growth-competition-death is the optimum iff availability A = -c x F-bar'(coverage); death rate fixes the common marginal value; for power-law harm the cost is a Lyapunov function, convergence from any start (shown from a random start with coefficient of variation 1). In a changing world the same dynamics with the learning rate slowing as experience grows | the condition on A is assumed, not measured; convergence time not given | read here M15: MY-F, MY-G; M19: MN-6 |
| IM5 tested when made, four outcomes; leaks | about 80 % die unselected, 50-80 % of the rest deleted; each cell meets hundreds to a few thousand of 5 x 10^5 to 5 x 10^6 forbidden items (round 2). Read here: "fewer than 1 % of T cells pass" both tests; a clone set that would dominate is absent in people who carry the molecule it cross-reacts with, and their answer to that target is weak | | round 2 (its IM5); read here F4: FR4-12; F6: FR6-9 |
| IM6 guards at the moment of use | quorum t near 10^4, condition "barely" met (round 2). Read here: a B cell needs a helper T cell recognising a second site on the same molecule; helper cells are the limiting resource; with fewer helpers the broad response occurs and the narrow matured one does not | linked recognition holds for protein targets; some non-protein targets raise the unmatured response without help | round 2 (its IM6); read here F6: FR6-2, FR6-4 |
| IM7 rewriting in rounds on copies | about 1,500 cells before mutation; rounds of 4-6 h over 2-3 weeks; about 90 % go round again; about 1,000-fold in binding; mutation rate 10^3-10^4 times normal (round 2). Read here: one case 30,000-fold through nine substitutions; in another system equilibrium binding did not rise at all and the on-rate rose 14 to 50 times; too strong an early binder stops its own stimulation | which quantity improves differs between systems; much from one model system | round 2 (its IM7); read here F4: FR4-4, FR4-7; F6: FR6-3, FR6-5 |
| IM8 order of presentation and broad entries | 69 % of simulated runs sequential, none simultaneous (round 2). Read here: no number; a mix of variants selects for binding to the aggregate (F4 4.2, last paragraph) | | round 2 (its IM8); read here F4: FR4-2 |
| IM9 rewrite an old entry or recruit a fresh one | 7 % of booster responders unmutated (round 2). Read here: prior exposure to the weaker site alone reverses the dominance order; pattern (b) of original antigenic sin: some variants are answered only through an older cross-reacting memory | | round 2 (its IM9); read here F6: FR6-8, FR6-12 |
| IM10 decision at one receptor by a resetting chain with a brake | N up to 20 steps, 2^N; one agonist against more than 10^5 non-agonists (round 2). Read here: nothing on the chain; a near-copy of the target, at low concentration and on other cells, can switch a response off | | round 2 (its IM10); read here F6: FR6-11 |
| IM11 memory: faster, larger, longer | first response peaks at 5-10 days, second at 1-3 (round 2). Read here: best discount time tau_mem = tau_c x prior / (count - 1), "years or decades"; protection lasts decades by turnover without the target persisting; first hit raises coverage by (1 + 1/theta)^(1/(1+alpha)), observed 100 to 1,000 times, implying theta of 10^-6 to 10^-4 and 0.1 to 1,000 targets present at a time; cost halves at one encounter per present target | model; one fitted data set; K of 10^5 to 10^7 | round 2 (its IM11); read here M19: MN-3, MN-4, MN-5 |
| IM12 the price of memory: the old entry beats the fresh one | four-component then nine-component vaccine (round 2). Read here: three patterns with their conditions; no size for the loss; mechanism "not known", two candidates; in the model, constant-factor growth of what was hit before makes the repertoire "very suboptimal" and a cap of 10^5 does not cure it, while growth falling with existing coverage does | F6's patterns are observations for influenza and a few systems; M19 is a model | round 2 (its IM12); read here F6: FR6-12, FR6-13; M19: MN-6 |
| IM13 heavy-tailed clone sizes; a null model | power law (round 2). Read here: nothing on the tail; breadth of a response as measured depends on the measurement in five stated ways | | round 2 (its IM13); read here F6: FR6-10 |
| IM14 entries generated blindly, knowledge in the screens | (round 2). Read here: the generation inside one body shields the inherited genes from selection; the inherited bias of generation is the prior of the learning model | | round 2 (its IM14); read here F4: FR4-12; M19: MN-1 |
| IM15 the target changes to escape | (round 2). Read here: a target must change more to escape the flexible unmatured layer than the rigid matured one (Frank's suspicion); in the model the environment does not react to the repertoire, and faster change only caps what can be learned | F4: one study and an inference; M19: by assumption | round 2 (its IM15); read here F4: FR4-4; M19: MN-1, MN-3 |

## 3. What round 2's file said was missing, and where it now stands

- **Immunodominance** ("still not covered"): now covered at book level, F6 whole (IR-C, IR-D).
- **Original antigenic sin**: round 2 had one opinion article; F6 6.3 gives the three patterns and says the
  mechanism is not known (IR-E).
- **The appendices of the 2015 model** ("where its optimum is derived"): read whole (IR-F, IR-G). The condition
  under which round 2's IM4 holds is now explicit (the availability must match the marginal saving in cost).
- **A price for autoimmunity set against the price of a miss in one cost function** (lost item IM-6): **still not
  had.** Neither model has a forbidden set; M19 puts what a receptor matches outside the optimisation (MN-1). The
  preprint on diversity against self-reactivity on disk (`arxiv-1910.13357-antibody-repertoire-least-damage`) was
  not in this reader's part and is unread.

## 4. What the texts do not hold, and what is unread

F4 and F6 date from 2002 and rest in places on single studies; they give no rate of harmful cross-reaction with
the body's own and no measured cost of original antigenic sin. M15 and M19 are models with a fixed or neutrally
drifting demand that does not react to the repertoire; the 2019 derivations are in a supporting appendix that is
not on disk (link in the entry's source page; not fetched: no download was allowed to this reader).

Unread on disk for this field (index part 1 of `SOURCES-INDEX-TREE.md`): the rest of Frank's book (chapters 1-3, 5,
7-16); the main text of the 2015 paper in this round (round 2 read it); `arxiv-1910.13357-antibody-repertoire-
least-damage`; `immunodominance-cd4-2015`; `immunodominance-cd8-2021`; the seven `mit-hst176-*` lecture files
(memory and death, B cells, T cells, activation, tolerance: the course-level material for IM5, IM6, IM7 and IM11);
`perelson-weisbuch-sfi-wp` (a scan without a text layer). Not had: Janeway's and Alberts' chapters (the owner).
