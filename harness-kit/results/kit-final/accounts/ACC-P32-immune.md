# ACC-P32: the immune repertoire, step 2 reading (reader P32, 10 December 2026)

Field account: `research-tree/build/units/kit-redo/FIELD-TREE-immune.md` (IR-A to IR-H, IM1 to IM15). In the field's
own terms; nothing carried over. No laboratory procedure is written. Places are line ranges of the plain copy
`text.txt` beside each original under `research-runs/kit-redo-2026-12-07/tree/immune/<key>/`.

| id | key | lines in plain copy | lines read | entries |
|---|---|---|---|---|
| X-164 | arxiv-1910.13357-antibody-repertoire-least-damage | 1737 | 1-1737 | P32-1 to P32-11 |
| X-167 | immunodominance-cd8-2021 | 584 | (see below) | |
| X-175 | mit-hst176-memorydeath | 991 | | |
| X-166 | immunodominance-cd4-2015 | 915 | | |
| X-174 | mit-hst176-mem_death_immun | 437 | | |

(The table is completed at the end of the file.)

---

# X-164. Mozeika, Fraternali, Dunn-Walters, Coolen 2019, "Roles of repertoire diversity in robustness of humoral immune response" (arXiv 1910.13357v1, draft)

Reading note. `text.txt` is in a legacy encoding: Greek letters are lost there. For the symbols a UTF-8 copy was made
from `orig.pdf` with `pdftotext -layout -enc UTF-8` into
`research-tree/build/units/kit-final/accounts/plain/X-164-utf8.txt` (1701 lines); laws below are written from it,
places are given in `text.txt` lines. Main text lines 1-630; Supplementary Information (SI) lines 631-1737. From
about line 985 on, the SI pages carry a second, older draft printed over them (interleaved letters, equations
numbered (70)-(130), an author's margin question at line 1024: "This is mathematically convenient but what is the
physical meaning of this assumption?"); what is legible of the SI is written below, the overlay is not.

The question the paper answers (lines 71-73): "whether age-related repertoire changes in diversity and target/self-Ag
affinity balance could explain the reduced efficacy of the humoral response in older people". This is the candidate
text for lost item IM-6 (a price for autoimmunity in one cost function with the price of a miss); the field account
(section 3, lines 129-132) records it unread.

## P32-1. Generation of the store: random rearrangement, then deletion of strong self-binders, then expansion and maturation (X-164, arxiv-1910.13357)
- What it is: B cells acquire a unique receptor gene by random rearrangement of segments; because rearrangement is
  random, the store binds self as well as targets. Negative selection (tolerance) deletes cells with "strong binding to
  self" so they cannot become antibody-secreting cells. In a response, cells binding the target are expanded, and in
  germinal centres cycles of hypermutation and "competitive selection for the best target Ag-binders" raise affinity.
  "Thus, the initial repertoire is altered by both positive and negative selection events, depending on binding to
  target and self Ags."
- Law: none stated (background). The trade-off is stated as a rule: "There is a trade-off between having a large
  enough shape space to be prepared for many different pathogen-associated Ags and yet reducing self-reactivity as far
  as possible to avoid self-damage" (lines 48-49).
- Sizes: "over 10^8 different genes by reassortment of less than 200 germline gene segments" (line 38).
- Conditions: in older people "selection events at different stages of B cell development, both positive and
  negative, are less effective", polyspecificity features rise in the naive pool, and overall B cell diversity falls
  (lines 66-69); with less T cell help the store may rely on "more T-independent responses" rather than matured
  specific antibodies that "dominate the immune response" (lines 63-65). Self-reactive antibodies in older people
  "does not usually indicate autoimmune disease", more likely "polyspecific" antibodies (lines 61-63).
- Cannot do: none stated.
- Depends on: none.
- Place: introduction, lines 37-69.

## P32-2. Affinity defined by its effect: the marginal drop in free antigen per unit of antibody released (X-164)
- What it is: an antibody type is classified by what its release does to two gauges (free target Ag, free self-Ag).
  Type mu is "more reactive" than nu if the same amount removes more target; "more self-reactive" likewise for self;
  "more reactive than self-reactive" if it removes more target than self. Affinity becomes a derivative measured by
  adding a small amount of one type into the current mixture.
- Law: [2] "r_mu(b) = - d log A_T(b) / d b_mu" at b = 0 (generalised affinity for b != 0); the self-affinity r^S_mu(b)
  the same with A_S. Chemical affinity r_mu = K+_mu / K-_mu = [AgAb]/([Ag][Ab]) ([1]). Classification: mu more reactive
  than self-reactive when (dA_T/db_mu) <= (dA_S/db_mu) (lines 138-146).
- Sizes: none stated.
- Conditions: the reservoir is "well mixed" and each measurement is taken at equilibrium (lines 102, 172-173).
  Single antibodies can bind several antigens: "What we may have empirically determined to be a specific target-Ag
  binding antibody may in fact be a polyspecific antibody where the binding to self-Ag is so small as to be unnoticed"
  (lines 199-202).
- Cannot do: none stated.
- Depends on: none.
- Place: "Measurement of antibody affinity", lines 131-146, 176-202; Figure 1 caption lines 168-173.

## P32-3. Release of antibody as a process that can only lower free antigen (X-164)
- What it is: antibody amounts b_mu(t) are released through valves; free target A_T(b) is non-increasing in each
  b_mu, so any release protocol with positive rates lowers it; release must also be throttled by self-antigen loss.
- Law: [3] "d b_mu / dt = f_mu(b)"; [4] "d A_T / dt = - A_T(b) sum_mu r_mu(b) f_mu(b) <= 0", so A_T is a Lyapunov
  function; [5] d b_mu/dt = f_mu(E(b), E^S(b)) with f "an increasing function of E(b) and a decreasing function of
  E^S(b)" (free target epitopes and free self-epitopes).
- Sizes: target has N_A epitopes; M antibody types (lines 100, 206).
- Conditions: constrained by "finite time, finite volume, finite amount of available Abs" (lines 225-227); "only a
  finite amount of reduced self Ag (off-target damage) can be tolerated" (line 229).
- Cannot do: does not fix f_mu; that is what P32-4 derives.
- Depends on: P32-2.
- Place: lines 204-239.

## P32-4. Principle of least damage: one action that prices the miss (free target over time) against harm to self (X-164)
- What it is: "Instead of guessing an equation for the Ab delivery rates", a "Darwinian approach": an evolved
  mechanism "reduces the target Ag as quickly as possible, to minimise the 'damage' done, while minimising the harmful
  binding to self Ag in the process". The damage from the target is the area under free target over time; the damage
  to self is the area of self-antigen removed over time; the self term enters with a Lagrange multiplier gamma, the
  single price that sets one against the other.
- Law: [6] S = integral L(b, db/dt) dt with L = A_T(b) - T(db/dt); [7] "D_A(t1 - t0) = integral A_T(b(t)) dt" (damage
  by free target: "equal to the amount of free Ag times the time it spends in the organism", cumulative); [8] D_S =
  integral A_S(b(t)) dt, damage to self over [t0,t1] = A_S(b(t0))(t1 - t0) - D_S; [9] "L = A_T(b) - T(db/dt) -
  gamma A_S(b)"; [10] Euler-Lagrange d/dt dT/d(db/dt) = - d/db [A_T(b) - gamma A_S(b)]. Kinetic term T(db/dt) = 1/2
  sum_mu Lambda_mu (db_mu/dt)^2, Lambda_mu > 0 = "inertia" of the delivery mechanism ("at least one set of further (as
  yet unspecified) variables play a role in the Ab delivery process").
- Sizes: the solution has 2M constants fixed by b(t0), b(t1) (lines 303, 309). 0 <= D_A <= A_T(b(t0))(t1 - t0)
  (line 274).
- Conditions: damage cumulative, "exposure to a large amount of Ag for a short time or a to a small amount of Ag for a
  longe time are equivalent" (lines 272-273). gamma > 0 means self removal is penalised; SI: "Values gamma < 0 lead to
  self-antigen removal and hence are not desirable" (text.txt line 1425).
- Cannot do: none stated here (see P32-11).
- Depends on: P32-3.
- Place: "Principle of least damage", "Interpretation of the action", "Determination of optimal antibody dynamics",
  lines 241-316; Materials and Methods "The Variational Problem", lines 564-607.

## P32-5. The release law: target pull minus priced self pull; at balance, every type's target affinity is a fixed multiple of its self affinity (X-164)
- What it is: the optimal release is second order ("Newtonian"): a force from free target times target affinity raises
  the rate of delivery of each type; a force from free self times self affinity, weighted by gamma, lowers it. At
  mechanical equilibrium the two balance and the ratio of free target to priced free self equals each type's ratio of
  self to target affinity, for all types at once.
- Law: [11] "Lambda_mu d^2 b_mu/dt^2 = A_T(b) r_mu(b) - gamma A_S(b) r^S_mu(b)"; [12] at Lambda_mu d^2b_mu/dt^2 = 0:
  "A_T(b) / (gamma A_S(b)) = r^S_mu(b) / r_mu(b)"; hence r_mu(b) = alpha(b) r^S_mu(b) for all mu, and at b = 0
  r_mu = alpha r^S_mu.
- Sizes: none stated.
- Conditions: A_S(b), r_mu(b) > 0 (line 327). Large Lambda_mu "reduce" the tendency to change db_mu/dt (line 315).
- Cannot do: none stated.
- Depends on: P32-4, P32-2.
- Place: lines 311-336.

## P32-6. Many individually weak antibodies remove antigen without matured ones (mean-field limit) (X-164)
- What it is: with M antibody types whose affinities each scale as 1/M, as M grows the free antigen depends only on
  two averages, the total affinity to target B_T(b) and to self B_S(b). "Thus our model predicts that it is possible
  to reduce target antigen without requiring affinity-matured antibodies, such as those produced in a T-dependent
  reaction, if a sufficient number of weaker binders are available."
- Law: exact equilibrium is a recursion [14]-[15] ("how to solve the non-linear recursion [14] analytically is not
  clear"); with r_mu -> r_mu/M, r^S_mu -> r^S_mu/M and M -> infinity: [16] "A_T(b) = A_T(0)/(1 + B_T(b)), A_S(b) =
  A_S(0)/(1 + B_S(b))", B_T(b) = (1/M) sum_mu r_mu b_mu, B_S(b) = (1/M) sum_mu r^S_mu b_mu; error O(phi(M)/M) ([38]).
- Sizes: none numeric.
- Conditions: A_T(0) = phi(M) A_T0, A_S(0) = phi(M) A_S0 with phi(M) = o(M) (lines 619-620); also true for
  multivalent antibodies (SI 1B, P32-10); the framework "can easily incorporate multiple Ags, chemical species binding
  Ab-Ag complexes, phagocytes" (lines 390-393).
- Cannot do: an explicit solution of the finite-M recursion is not given.
- Depends on: P32-2.
- Place: "Free Ag reduced by large numbers of 'weak' antibodies", lines 340-393; "Mean-Field Limit", lines 609-625.

## P32-7. Where each type binds only target or only self, the self-binders are not used at all (X-164)
- What it is: in the reduced (macroscopic) equations, if no type binds both (r . r^S = 0), the target and self parts
  decouple; the target part removes antigen at a rate set by the squared norm of target affinities; the self part has
  only the trivial solution, "i.e. self-reactive Abs are not used".
- Law: [17] Lambda_mu d^2b_mu/dt^2 = A_T(0) r_mu / ((1+B_T)^2 M) - gamma A_S(0) r^S_mu / ((1+B_S)^2 M); [18]
  d^2B_T/dt^2 = A0T |r|^2/(1+B_T)^2 - gamma A0S (r . r^S)/(1+B_S)^2 and d^2B_S/dt^2 = A0T (r . r^S)/(1+B_T)^2 - gamma
  A0S |r^S|^2/(1+B_S)^2, with x . y = (1/M) sum_mu lambda_mu^-1 x_mu y_mu; [22] "dB_T/dt = sqrt(2 A0T |r|^2 B_T/(1 +
  B_T))"; B_T(t) <= sqrt(2 A0T |r|^2) t, saturated as t -> infinity; A_T/A_T(0) >= (1 + sqrt(2 A0T |r|^2) t)^-1;
  [23] dB_S/dt = sqrt(-2 gamma A0S |r^S|^2 B_S/(1+B_S)) so B_S = 0 for gamma > 0.
- Sizes: none numeric.
- Conditions: Lambda_mu = lambda_mu phi(M)/M with phi(M) = o(M) (line 398); start from rest, b_mu = db_mu/dt = 0
  (lines 413-415).
- Cannot do: none stated.
- Depends on: P32-5, P32-6.
- Place: "Reduced macroscopic description", lines 394-466; SI 2B, lines 1385-1425.

## P32-8. With polyspecific antibodies, removal is faster the more diverse the store and slower the more self-reactive (X-164)
- What it is: when types bind both, the equilibrium regime requires every type's target affinity to be the same
  multiple alpha of its self affinity; alpha^-1 is "a degree of self-reactivity". Removal then has a time constant
  tau that falls with the variance (the store's "diversity") and the mean of the self-affinities; the half-life of
  free target is at least tau/alpha. "Ag removal is faster in a more diverse repertoire, and slower when the
  repertoire has higher self-reactivity."
- Law: regime only when r_mu = alpha r^S_mu for all mu, then B_T = alpha B_S (lines 470-474); [24] d^2B_S/dt^2 = A0S
  |r^S|^2 [alpha beta/(1+alpha B_S)^2 - gamma/(1+B_S)^2], beta = A0T/A0S; [25] mean antibody B~ = (r^S . 1)|r^S|^-2
  B_S; [27] dB_S/dt = sqrt(2 A0S |r^S|^2 (beta alpha B_S/(1+alpha B_S) - gamma B_S/(1+B_S))); [28] "B_S(t) <= t/tau"
  (saturated as t -> infinity); [29] "tau = 1/sqrt(|r^S|^2 2 A0S (beta - gamma))"; [30] A_T(b(t))/A_T(0) = 1/(1 +
  alpha B_S(t)) >= 1/(1 + alpha t/tau); "tau/alpha is a lower bound for the half-life of free target Ag"; the lower
  bound for the half-life of self-Ag is tau (lines 504-505); [31] |r^S|^2 = w(lambda)[sigma^2_lambda(r^S) +
  m^2_lambda(r^S)], w(lambda) = (1/M) sum_mu lambda_mu^-1; "tau is monotonically decreasing with the variance ... and
  the mean". SI [116]-[118]: with all lambda_mu = lambda, lambda |r^S|^2 = sigma^2(r^S) + m^2(r^S); with lambda_mu
  ordered lambda_1 <= ... <= lambda_M, tau(lambda) is bounded between the values for lambda_M and lambda_1
  (UTF-8 copy lines 1592-1603; overlaid, partly legible).
- Sizes: numerical solutions (SI Figures 5-8) at A0S |r^S|^2 = 10 and: Fig. 5 alpha = 10, beta = 0.01, gamma = 0.0009;
  Fig. 6 alpha = 10, beta = 0.01, gamma = 0.009; Fig. 7 alpha = 1 (the older-draft caption printed over it says 0.1),
  beta = 0.01, gamma = 0.009; Fig. 8 alpha = 0.1, beta = 0.01, gamma = 0.0009; Fig. 9 compares bound [106] with a
  solution at alpha = 10, gamma = 0.009 and alpha = 0.1, gamma = 0.0009, beta = 0.01 (text.txt lines 1499-1609,
  1666-1671; UTF-8 copy lines 1473-1574, 1634-1640).
- Conditions: the bound needs the monotonicity condition [103] "beta/alpha > gamma for alpha > 1, and alpha beta >
  gamma for alpha < 1"; the square root in [101] is real if gamma/(1+B_S) - beta/(1+alpha B_S) - gamma + beta >= 0,
  which at B_S = 0 and B_S = infinity reduces to alpha beta >= gamma and beta >= gamma ([102]); for alpha > 1 the
  right side of [101] has a maximum at B_S* = [alpha(beta - gamma) + (alpha - 1) sqrt(alpha beta gamma)] / [alpha(alpha
  gamma - beta)] when beta/alpha < gamma <= beta ([108]-[109]) (SI lines 1462-1496).
- Cannot do: none stated beyond P32-11.
- Depends on: P32-5, P32-6.
- Place: Results, lines 467-514; SI 2B, lines 1426-1535, 1617-1645.

## P32-9. The two damages bounded together: "normal" response when antibodies bind target alpha times more than self, "autoimmune" when less (X-164)
- What it is: normalised damage from target per unit time and normalised damage to self per unit time are bounded by
  functions of t/tau; plotted against each other they separate two regimes. For alpha > 1, "a large decrease of free
  target Ag and a small decrease in free self-Ag per unit of time"; for alpha < 1 "the opposite". "the normal response
  is 'accelerated' by a larger alpha and increased repertoire diversity, but, for the same repertoire diversity, the
  autoimmune response is slower."
- Law: [32] delta_A(t) = (1/t) integral_0^t dt'/(1 + alpha B_S(t')), delta_S(t) = (1/t) integral_0^t dt'/(1 + B_S(t'));
  [33] "delta_A(t) >= (tau/(alpha t)) log(1 + alpha t/tau)"; [34] "delta_S(t) >= (tau/t) log(1 + t/tau)"; damage to
  self 1 - delta_S(t) <= 1 - (tau/t) log(1 + t/tau). SI: for alpha = 1 the bounds are linearly related, delta*_A = 1 -
  (1 - delta*_S); for alpha > 1, delta*_A < 1 - (1 - delta*_S), "for a large reduction in delta*_A we have a small
  increase in 1 - delta*_S"; for alpha < 1 a small reduction in delta*_A costs "a large increase in the damage to self"
  (UTF-8 copy lines 1580-1583; text.txt lines 1609-1616). delta*(x) -> 1 as x -> 0 and -> 0 as x -> infinity.
- Sizes: Figure 2 plots alpha = {10^-3, 10^-2, 10^-1}, alpha = 1, alpha = {10, 10^2, 10^3}; time t/tau in [0,
  infinity) (lines 596-598). 0 <= delta_A, delta_S <= 1.
- Conditions: regime [103] (P32-8).
- Cannot do: none stated.
- Depends on: P32-4, P32-8.
- Place: Results, lines 516-542; Figure 2, lines 596-598; SI lines 1541-1616.

## P32-10. The same law holds for bivalent antibodies and for a removal step by phagocytes (SI) (X-164)
- What it is: (a) with a phagocytic species P that binds antigen-antibody complexes (four reactions [39]), free antigen
  follows a recursion whose solution needs the root of a polynomial of order M_S + M_A ([56]); the limit of strong
  binding to P (r -> infinity, "AbAg + P -> AbAgP" irreversible) and the large-repertoire limit M -> infinity "commute",
  so the equilibrium framework also describes "irreversible processes, such as Ag 'removal'". With P(0) = 0, [59] A_S(b)
  = sum_u A^S_u(0)/(1 + B^S_u(b)), A_T(b) = sum_v A^T_v(0)/(1 + B^T_v(b)). For M_A + M_S = 2 the function is a root of a
  quadratic with one positive solution when A_T(0) + A_S(0) <= P(0) ([60]-[62]). (b) Bivalent antibodies with univalent
  target and self antigen ([63]-[71]): in the weak regime "the amount of free Ag is not affected by the valency of
  Abs", recovering [59].
- Law: as quoted; [71] A_S(b) = A_S(0)/(1 + (1/M) sum_mu r^S_mu b_mu), A_T(b) = A_T(0)/(1 + (1/M) sum_mu r^N_mu b_mu).
- Sizes: none numeric.
- Conditions: weak affinities r = O(M^-1), M_A, M_S = O(M^0), initial amounts o(M) (lines 788-793); expressions hold
  when b != 0 (line 885).
- Cannot do: for P(0) > 0 "this could be non-nontrivial" (line 967).
- Depends on: P32-6.
- Place: SI 1A, lines 633-1000; SI 1B, lines 1008-1138 (overlaid).

## P32-11. Many targets and many self antigens: each pair of target and self antigen reduces to one particle in a potential (SI) (X-164)
- What it is: with M_A targets and M_S self antigens the total potential is A(B^T, B^S) = A_T - gamma A_S; the dynamics
  of the macroscopic averages B^T_v, B^S_u is that of particles with "masses" 1/|r_v|^2 and 1/|r^S_u|^2. If M_A = M_S
  and each antibody type binds exactly one target and one self antigen, equilibrium requires r_v = alpha(v,u) r^S_u;
  after relabelling, each pair obeys a single equation with B^T_v = alpha(v) B^S_v, conservative when P(0) = 0.
- Law: [72] Lambda_mu d^2b_mu/dt^2 = - d/db_mu [A_T(b) - gamma A_S(b)]; [80] (r_v . r^S_u)^2 = |r^S_u|^2 |r_v|^2, true
  "if and only if r = alpha(v,u) r^S_u"; [85] (1/|r^S_v|^2) d^2B^S_v/dt^2 = - d/dB^S_v [A0T_v/(1 + alpha(v) B^S_v) -
  gamma A0S_v/(1 + B^S_v)]; energy [86] conserved.
- Sizes: none numeric.
- Conditions: Lambda_mu >= 0, gamma >= 0 (line 1147); orthogonality r_v . r_k = 0 for k != v.
- Cannot do: none stated.
- Depends on: P32-7, P32-8.
- Place: SI 2A, lines 1140-1351.

## Limits stated by X-164 (for all entries above)
"The mathematical framework in the form developed here can for now only be used to model the immune response to a
finite amount of Ag, with a fixed repertoire of Abs. Adaptation of the affinities of Abs to target Ag via affinity
maturation (22) is not yet included." Antigen reproduction and death are not included (they could be added "by
introducing (partially stochastic) Ag reproduction and death") (lines 556-562). The older draft printed over the SI
sketches that addition (antigen growth with Gaussian noise, equations (127)-(130), lines 985-1017) but it is not
legible enough to write. The paper is a model: no measured repertoire, no fitted parameter; the figure values are
chosen. The Discussion states the reading for older age as an explanation, not a measurement (lines 545-554).

