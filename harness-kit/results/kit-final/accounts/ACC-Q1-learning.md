# Account Q1: the learning bank, the unread parts of X-339 (Gallager ch. 6) and X-340 (Zukerman)

Reader Q1, step 2 of the kit's final-design round (brief `research-tree/build/briefs/KIT-FINAL-STEP2-READ.md`).
Field's own terms only; no judgment, no design. The parts read before (Gallager s.6.7 and 6.7.1, chapter lines
1534-1962; Zukerman s.20.1, lines 14864-15253) are in `research-tree/build/units/kit-redo/FIELD-KIT-learning.md`
entry "D1, D2"; they were not read again here. Purpose the texts were fetched for (STEP1-TEXTS.jsonl rows X-339,
X-340): "the law of a network where work returns to a station (rework, re-entry)"; for Zukerman "same; worked examples
with numbers". A section was taken as inside the purpose when it is the network law itself or a law the network
results are built from (the single-station M/M/1 and M/M/m laws whose product the network distribution is,
reversibility and Burke's theorem on which the proof rests, Little's formula used for network delay), or a worked
network case.

Notation. Gallager's plain copy (`mit6_262s11_chap06.txt`) has lost its Greek letters (the PDF's symbol font); lambda,
mu, rho, nu, pi below are restored from the equations' context and the definitions next to them. Zukerman's plain copy
keeps them in most places.

| id | key | plain copy, lines | lines read now | entries |
|---|---|---|---|---|
| X-339 | D1, D2 (Gallager) | `D1-2-gallager-6262/mit6_262s11_chap06.txt`, 2,972 | 712-765, 1049-1533, 2215-2276, exercises 2533-2548, 2587-2695, 2734-2740, 2794-2857 (797 lines) whole; the openings of every other section and exercise | 9 (Q1-1 to Q1-9) |
| X-340 | D1, D2 (Zukerman) | `D1-2-zukerman-queueing/1307.2968.txt`, 16,231 | 5393-5445, 5811-5873, 5906-5988, 6121-6745, 7380-8334, 9968-10282, 10629-10762, 14845-14863, 15254-15488 (2,482 lines) whole; headings of every other chapter | 23 (Q1-10 to Q1-32) |

## X-339, Gallager, Discrete Stochastic Processes, chapter 6: what the unread part holds, section by section

- 6.1 Introduction and 6.1.1 sampled-time approximation (lines 1-289): definition of a countable-state Markov process
  (embedded chain plus exponential holding intervals), the M/M/1 queue as its example (Example 6.1.1, line 115), and
  its approximation by a sampled-time chain. General process machinery; outside the purpose; not read beyond the
  openings.
- 6.2 Steady-state behaviour of irreducible Markov processes, 6.2.1 to 6.2.5 (lines 290-711): renewal argument for
  the fraction of time in each state, p_j in terms of the embedded chain's pi_j, solving for p_j directly. Machinery;
  outside; openings only.
- 6.2.6 Pathological cases (lines 712-765): read whole, because its example is a single station whose service slows
  as the queue grows (entry Q1-7).
- 6.3 Kolmogorov differential equations (lines 766-966): transient probabilities P_ij(t); its example 6.3.1 is a
  queueless M/M/1 (no waiting room). Transient machinery; outside; opening only.
- 6.4 Uniformization (lines 967-1048): adding self-transitions so that all states have the same rate. Outside as
  machinery; what the summary says of it is in Q1-6.
- 6.5 Birth-death processes (lines 1049-1165): read whole (Q1-1, Q1-2).
- 6.6 Reversibility for Markov processes (lines 1166-1533): read whole (Q1-3, Q1-4, Q1-5, Q1-6).
- 6.8 Semi-Markov processes and 6.8.1 the M/G/1 queue (lines 1963-2214): processes whose holding times have any
  distribution; the M/G/1 queue viewed at departure epochs. A generalisation of the process, not a network with
  returns; outside; openings only.
- 6.9 Summary (lines 2215-2276): read whole; its lines on reversibility, Burke and Jackson are folded into Q1-4 to Q1-6.
- 6.10 Exercises (lines 2277-2967): the openings of all 33 were looked at; the ones on stations and networks were read
  whole: 6.14 (finite room), 6.16 (split stream), 6.17 (tandem with feedback), 6.19 (closed cycle), 6.21, 6.24 (Jackson
  network with s servers per node), 6.25 to 6.27 (truncated reversible process, multi-class loss system); Q1-8, Q1-9,
  Q1-6. The rest (6.1 to 6.13, 6.15, 6.18, 6.20, 6.22, 6.23, 6.28 to 6.33) are drills on Markov-process machinery,
  LCFS service, branching, sampled-time M/D/m/m and semi-Markov processes; outside; openings only. The exercises give
  no answers.

## Q1-1. Birth-death steady state and the M/M/1 station laws (X-339 Gallager, D1, D2)
- What it is: a process that moves only between neighbouring states (arrival up, departure down) settles to a steady
  state fixed by the balance of flows across each cut between i and i+1; for the M/M/1 queue (Poisson arrivals rate
  lambda, exponential service rate mu) this gives a geometric number in system, and Little's formula turns it into
  times.
- Law: cut balance "p_i lambda_i = p_{i+1} mu_{i+1}" (6.36); with rho_i = lambda_i/mu_{i+1}, p_i = p_0 prod_{j=0}^{i-1}
  rho_j (6.37), p_0 = 1/(1 + sum_{i>=1} prod_{j<i} rho_j) (6.38). M/M/1: rho = lambda/mu, p_i = (1 - rho) rho^i (6.39);
  Pr{X(t) >= i} = rho^i; E[X(t)] = rho/(1 - rho) (6.40); E[system time] = 1/(mu - lambda) (6.41); E[queueing time] =
  rho/(mu - lambda) (6.42); E[number in queue] = rho^2/(1 - rho) (6.43). (Right-hand sides partly lost in the plain
  copy; restored from the derivations printed beside them.)
- Sizes: none stated (no numbers; the dependence is the size): all quantities "approach infinity as 1/(1 - rho)" as
  rho approaches 1 (lines 1124-1125).
- Conditions: rho < 1 "required for positive recurrence" (line 1093). At rho = 1 the embedded chain is null-recurrent
  and the steady-state probabilities "can be viewed as being all 0 or as failing to exist" (lines 1125-1127). Scaling:
  numbers in system and in queue depend only on rho, so speeding arrivals and service by the same factor leaves them
  unchanged, while system time and queueing time fall by that factor (lines 1121-1124). Arrival and service rates may
  vary with the number present; the same method applies but (6.37), (6.38) "can become quite messy" (lines 1129-1133).
- Cannot do: none stated in the section beyond the rho < 1 limit.
- Depends on: Little's formula (Theorem 4.5.3 of the book, not in this chapter).
- Place: s.6.5, pp.280-282, eqs 6.36-6.43, lines 1049-1128.

## Q1-2. The station with m servers (M/M/m) (X-339 Gallager, D1, D2)
- What it is: with m exponential servers of rate mu each, the departure rate is i mu while i < m customers are present
  and m mu once all servers are busy; the station is a birth-death process with these rates.
- Law: rho = lambda/(m mu); p_i = p_0 (m rho)^i / i! for i <= m (6.44); p_i = p_0 rho^i m^m / m! for i >= m (6.45);
  sum_{i>=m} p_i = p_0 (m rho)^m / [m!(1 - rho)]; p_0 = [ (m rho)^m / (m!(1 - rho)) + sum_{i=0}^{m-1} (m rho)^i / i! ]^-1
  (6.46).
- Sizes: Figure 6.10 draws m = 3 (rates mu, 2 mu, 3 mu, 3 mu, ...); no numbers.
- Conditions: a solution exists if rho < 1 (line 1156). "Nothing simplifies much in this sum" (line 1157).
- Cannot do: none stated.
- Depends on: Q1-1.
- Place: s.6.5, pp.281-282, eqs 6.44-6.46, lines 1129-1164.

## Q1-3. Reversibility, and guessing the backward process to prove a steady state (X-339 Gallager, D1, D2)
- What it is: a Markov process in steady state run backwards in time is again a Markov process with the same holding
  rates nu_i and the same steady-state probabilities; its backward rates are fixed by p_i q*_ij = p_j q_ji. If one
  guesses the backward rates and the probabilities and they satisfy two sets of equations, the guess is proved
  correct. This is the method by which the Jackson-network result (D1, D2) is shown.
- Law: backward embedded chain pi_i P*_ij = pi_j P_ji (6.47); p_i = (pi_i/nu_i) / sum_k (pi_k/nu_k) (6.48);
  q*_ij = nu_i P*_ij (6.49); p_i q*_ij = p_j q_ji (6.50). Reversible means q*_ij = q_ij for all i, j. Lemma 6.6.1: the
  process is reversible if and only if its embedded chain is. Theorem 6.6.1: nonnegative p_i summing to 1 with
  sum p_i nu_i < infinity and p_i q_ij = p_j q_ji (6.51) are the steady-state probabilities and the process is
  reversible. Theorem 6.6.2: positive p_i summing to 1 with sum p_i nu_i < infinity, and nonnegative q*_ij with
  sum_j q*_ij = sum_j q_ij for all i (6.52) and p_i q_ij = p_j q*_ji (6.53), make p_i the steady state and q*_ij the
  backward rates. Theorem 6.6.3: every birth-death process with a steady-state solution is reversible.
- Sizes: none stated.
- Conditions: irreducible process; a solution of the steady-state equations with sum p_i nu_i < infinity. "Jackson
  networks ... and many more complex networks of queues" are not reversible, but their backward process "has
  interesting properties that can be deduced, at least intuitively"; Theorem 6.6.2 lets one use "whatever combination
  of intuitive reasoning and wishful thinking we desire to guess" and then verify (lines 1293-1311).
- Cannot do: the theorem verifies a guess; it does not produce one.
- Depends on: the steady-state equations of s.6.2 (6.23), not read here.
- Place: s.6.6, pp.282-285, eqs 6.47-6.54, Lemma 6.6.1, Theorems 6.6.1-6.6.3, lines 1166-1364.

## Q1-4. Burke's theorem: the output of an M/M/1 station (X-339 Gallager, D1, D2)
- What it is: because the M/M/1 process is reversible, its departures look like the arrivals of the backward system;
  so the output stream of a station in steady state is again Poisson, and the station's present contents say nothing
  about its past departures.
- Law: Theorem 6.6.4: "Given an M/M/1 queueing system in steady state with lambda < mu, a) the departure process is
  Poisson with rate lambda, b) the state X(t) at any time t is independent of departures prior to t, and c) for FCFS
  service, given that a customer departs at time t, the arrival time of that customer is independent of the departures
  prior to t."
- Sizes: none stated.
- Conditions: steady state, lambda < mu. Parts a) and b) hold for any birth-death process in steady state with
  q_{i,i+1} = lambda for all i, M/M/m included; part c) also holds for M/M/m (reference [22]) but "the argument here
  is not adequate since the first customer to enter the system might not be the first to depart" (lines 1425-1428).
  Part c) does not hold for sampled-time M/M/1 queues, which do not allow an arrival and a departure in the same
  increment (lines 1398-1400).
- Cannot do: see conditions; the argument for c) needs FCFS.
- Depends on: Q1-3 (Theorem 6.6.3), Q1-1.
- Place: s.6.6, pp.285-286, Theorem 6.6.4, Figure 6.12, lines 1366-1428.

## Q1-5. Stations in tandem: independent contents and independent times (X-339 Gallager, D1, D2)
- What it is: the Poisson output of the first M/M/1 station feeds the second, which is therefore M/M/1 as well; the
  first station's state at time t is independent of the second's; under FCFS a customer's time in the second station
  is independent of its time in the first, so the total time through both is the sum of two independent random
  variables.
- Law: none stated as a formula; the chain of argument rests on Burke's b) and c) (lines 1450-1470).
- Sizes: none stated.
- Conditions: service at station 2 IID exponential, independent of arrivals to both stations and of service at
  station 1; departures from 1 enter 2 instantly; lambda < mu_1 and lambda < mu_2 (Figure 6.13; the comparison sign is
  lost in the plain copy); FCFS for the time result. "The same argument can be applied to more than 2 queueing systems
  in tandem ... [and] to more general networks of queues, each with single servers with exponentially distributed
  service times. The restriction here is that there can not be any cycle of queueing systems where departures from
  each queue in the cycle can enter the next queue in the cycle" (lines 1472-1475). The combined process (X(t), Y(t))
  "is not reversible since there is no transition in which X(t) increases and Y(t) simultaneously decreases" (lines
  1525-1532).
- Cannot do: networks with a cycle (feedback) are outside this argument; s.6.7 treats them (D1, D2).
- Depends on: Q1-4.
- Place: s.6.6, pp.286-287, Figure 6.13, lines 1430-1475 and 1525-1532.

## Q1-6. One station with feedback: arrivals not Poisson, exit stream Poisson (X-339 Gallager, D1, D2)
- What it is: (the account's D1 holds the Zukerman form of this case; this is Gallager's.) A single M/M/1 station
  whose finished work leaves with probability Q and returns at once to its own input with probability 1 - Q. Each
  outside arrival "spawns a geometrically distributed set of departures and simultaneous re-entries", so the total
  arrival stream into the queue is not Poisson. In the Markov description the returns are self-loops of a state on
  itself, so the process is the same as one without them and with service rate mu Q; Burke's theorem then makes the
  stream leaving the system Poisson.
- Law: P{X(t) = i} = (1 - rho) rho^i with rho = lambda/(mu Q) (lines 1503-1504); exogenous output Poisson of rate
  lambda (Figure 6.14 caption, "Assuming that mu > lambda/Q"). The summary: "The addition of self transitions does not
  change the process itself, but can be used to adjust the transition rates nu_i to be the same for all states"
  (uniformization, s.6.9, lines 2244-2250). Summary: Burke's theorem "allowed us to look at simple queueing networks with no feedback and to understand how feedback complicates the problem" (lines 2254-2256).
- Sizes: none stated; Figure 6.15 draws the case mu much greater than lambda.
- Conditions: single server, IID exponential service independent of arrivals; leave-or-return choices IID and
  independent of arrivals and service times; rho < 1. Exercise 6.17 d) puts the question for a tandem whose second
  station has such feedback with an extra Poisson input: "Is the departure process from the combined system Poisson?
  Which of the three input processes to system 2 are Poisson? Which of the input processes are independent?" (lines
  2616-2647; no answer given).
- Cannot do: the text says the feedback case cannot be handled by the tandem argument (Q1-5) and moves to Jackson
  networks for it.
- Depends on: Q1-4, Q1-3.
- Place: s.6.6, pp.287-288, Figures 6.14 and 6.15, lines 1476-1523; summary s.6.9 lines 2244-2256; Exercise 6.17, lines 2616-2647.

## Q1-7. A station that slows as its queue grows has no steady state (X-339 Gallager, D1, D2)
- What it is: a variant of M/M/1 in which "the server becomes increasingly rattled and slow as the queue builds up,
  and the customers become almost equally discouraged about entering". The embedded chain still has a steady state,
  but the process drifts to ever larger states where transitions become rarer: "the number of transitions per unit
  time goes to 0 with increasing time", and "the process can not be viewed as having any sort of steady state".
- Law: steady state of the process needs a solution of (6.23) with sum p_i = 1 and sum pi_i/nu_i < infinity (the
  restriction the chapter adopts, lines 762-765); in the example nu_i falls geometrically with i.
- Sizes: Figure 6.8: each node i has rate nu_i = 2^-i; embedded chain P_{i,i+1} = 0.4 and P_{i,i-1} = 0.6 for i >= 1,
  so the embedded chain is positive recurrent, while q_{i,i+1} > q_{i+1,i} and the process drifts right (lines
  733-737).
- Conditions: the opposite pathology: a solution with sum p_i = 1 but sum p_i nu_i = infinity ("irregular" processes
  that pass through infinitely many states in finite time, transient or null-recurrent embedded chains) also has no
  meaningful steady state (lines 740-765).
- Cannot do: the chapter restricts itself afterwards to processes with a steady-state solution and sum p_i nu_i <
  infinity; "processes for which sum pi_i/nu_i = infinity ... are not very robust" (line 764).
- Depends on: Q1-1 (the M/M/1 it varies).
- Place: s.6.2.6, pp.274-275, Example 6.2.1, Figure 6.8, lines 712-765.

## Q1-8. A station with no waiting room turns work away (X-339 Gallager, D1, D2)
- What it is: exercise cases of loss stations: arrivals that find the room full are turned away for good; adding a
  second worker who halves the service time but removes the waiting place changes the rate turned away. A multi-class
  loss system with m servers is the truncation of independent infinite-server systems.
- Law: Exercise 6.25: if a reversible process is restricted to a subset B (q_ij = 0 for i in B, j not in B), the new
  process is reversible with the old probabilities renormalised on B (to be shown). Exercise 6.26 c): probability of n
  in service Q_n = p(0,0) rho^n / n! for 0 <= n <= m, rho = rho_A + rho_B, rho_A = lambda_A/mu_A, rho_B =
  lambda_B/mu_B. Exercise 6.27 b): a service time that is a weighted sum of exponentials gives the same distribution of
  customers as the M/M/m/m queue "with equal mean service time" (stated as the result to be shown).
- Sizes: Exercise 6.14: room for at most two customers; potential customers Poisson at 10 per hour; exponential
  service of mean 4 minutes; then bookie and assistant together serve in mean 2 minutes with room for one only
  (lines 2533-2548). No answers given.
- Conditions: Poisson arrivals, exponential service, turned-away customers never return.
- Cannot do: none stated.
- Depends on: Q1-1, Q1-3.
- Place: s.6.10, Exercises 6.14 (lines 2533-2548), 6.25-6.27 (lines 2817-2857).

## Q1-9. Exercise cases on networks: split stream, closed cycle, s servers per node (X-339 Gallager, D1, D2)
- What it is: questions (without answers) that apply the network results: a Poisson stream split with probability Q
  into a pre-processing station then a second station (is each input Poisson? the joint distribution); a closed
  network of three customers "doomed forever to cycle between node 1 and node 2" (four-state process, rate of leaving
  node 1, rate at which one customer cycles, reversibility of the closed network); a k-node Jackson network with s
  servers at each node; a FCFS station with two Poisson classes (the departure process of class A).
- Law: Exercise 6.24: with lambda_j = sum_{i=0}^k lambda_i Q_ij and lambda_i < s mu_i, "the steady-state probability
  of state m is Pr{m} = prod_{i=1}^k p_i(m_i), where p_i(m_i) is the probability of state m_i in an (M, M, s) queue"
  (to be shown by extending the text's argument).
- Sizes: Exercise 6.19: three customers, two nodes, mu_2 < mu_1 (lines 2665-2695). Exercise 6.16 conditions mu_1 >
  Q lambda and mu_2 > lambda (lines 2587-2615).
- Conditions: as in the D1, D2 assumptions; FCFS; service times independent of the customer and of the other node.
- Cannot do: none stated.
- Depends on: D1, D2 (Jackson networks, s.6.7), Q1-2, Q1-4.
- Place: s.6.10, Exercises 6.16 (lines 2587-2615), 6.19 (lines 2665-2695), 6.21 (lines 2734-2740), 6.24 (lines
  2794-2816).

## X-340, Zukerman, Introduction to Queueing Theory and Stochastic Teletraffic Models: what the unread part holds

Greek letters are lost in much of this plain copy too (lambda, mu, rho, pi); restored below from the text's own
definitions next to each formula. Page numbers are the book's running heads in the plain copy.

- Ch. 1 Background on probability (lines 1-4141): class O in STEP2-PARTLY-READ; not read.
- Ch. 2 Stochastic processes (lines 4142-6120): 2.1 to 2.4.7, 2.4.9, 2.5.1 to 2.5.5, 2.5.9 and 2.6 are the
  mathematics of point processes, Markov chains and renewal (outside; headings only). Read whole: 2.4.8 and 2.5.10
  Reversibility (the basis of the network result, Q1-10), 2.5.6 to 2.5.8 multi-dimensional chains, successive
  substitution and the curse of dimensionality (the state space of a network of stations, Q1-11).
- Ch. 3 General queueing and teletraffic concepts (lines 6121-6745): read whole (Q1-12 to Q1-17).
- Ch. 4 Simulations (lines 6746-7016): confidence intervals and the simulation of a G/G/1 queue; method of
  estimating, not a law of a network with returns; outside; headings only.
- Ch. 5 Deterministic queues (lines 7017-7379): D/D/1, D/D/k, D/D/k/k with fixed times; single stations without
  returns; outside; headings only.

## Q1-10. Reversibility and detailed balance (X-340 Zukerman, D1, D2)
- What it is: (Gallager's form is Q1-3.) A stationary chain run backwards is a Markov chain; it is time reversible
  when the backward transition probabilities equal the forward ones, which happens exactly when a probability vector
  solves the detailed balance equations; that vector is then the stationary distribution. A continuous-time chain
  spends exponential time of the same parameter in each state run backwards, so it is reversible when its embedded
  chain is. Every birth-and-death process is reversible, because over a long period the transitions i to i+1 and
  i+1 to i are equal in number.
- Law: Q_ij = pi_j P_ji / pi_i (222); "pi_i P_ij = pi_j P_ji for all i, j" (223) "is also a necessary and sufficient
  condition for time reversibility"; continuous time: pi_i Q_ij = pi_j Q_ji for all adjacent i, j (254);
  T_{i,i+1}(L)/L = T_{i+1,i}(L)/L (255), pi_i Q_{i,i+1} = pi_{i+1} Q_{i+1,i} (256).
- Sizes: none stated.
- Conditions: irreducible, aperiodic, stable chain that has run "for a long time to achieve stationarity"; for the
  counting argument L "arbitrarily long" so the one unreturned transition is negligible.
- Cannot do: none stated.
- Depends on: none in the parts read.
- Place: s.2.4.8, pp.92-93, eqs 219-223, lines 5393-5445; s.2.5.10, pp.101-102, eqs 253-256, lines 5906-5988.

## Q1-11. Many stations make the state space too large to solve (X-340 Zukerman, D1, D2)
- What it is: a chain whose state is a vector (the number present at each of several stations) is converted to a
  one-dimensional chain by numbering the vectors; large finite systems are solved by successive substitution; but the
  number of states grows as a power of the number of stations, and the steady-state equations can no longer be solved
  in reasonable time.
- Law: successive substitution: isolate pi_i in the i-th equation of 0 = pi Q (251) to get pi = pi Q^ (252); start
  from any vector (for example all ones), substitute repeatedly, stop when successive values are within 10^-6, then
  normalise. Jacobi uses only the previous iteration's values; Gauss-Seidel feeds each new value in at once;
  successive over-relaxation speeds it up (lines 5837-5858).
- Sizes: "a 49 cell GSM mobile network ... every cell has 23 voice channels": with Poisson arrivals, exponential call
  times and exponential cell sojourn times the number of states is 24^49 (printed "2449"), "so a numerical solution of
  the steady-state equations is computationally prohibitive" (lines 5866-5872). Stopping distance 10^-6 (line 5851).
- Conditions: successive substitution "normally works well" when Q is "large but finite".
- Cannot do: the curse of dimensionality: in many applications Q "is too large", and "the case of a large state space
  ... is common in practice" (lines 5862-5864). (Simulation, s.2.5.9, is the text's next resort; not read.)
- Depends on: none.
- Place: s.2.5.6-2.5.8, pp.99-100, eqs 251-252, lines 5811-5873.

## Q1-12. Utilization: the busy share of a server equals arrival rate over service rate (X-340 Zukerman, D1, D2)
- What it is: over a long period, work in equals work done; so in a stable single-server queue with any arrival
  process and any service distribution the share of time the server is busy is lambda/mu, and the chance the system
  is empty is one minus that. For several servers, the utilization is the average of each server's busy share.
- Law: "U^ = lambda/mu" (266); "pi_0 = 1 - U^ = 1 - lambda/mu" (267); also by Little's formula on the server alone:
  E[N_s] = lambda (1/mu) = U^ (lines 6369-6383); conventions A = lambda/mu, rho = A/k; for G/G/1, E[N_s] = rho = U^
  (276, 277).
- Sizes: two identical servers busy 0.4 and 0.6 of the time give utilization 0.5 (lines 6205-6206); 0 <= U^ <= 1; an
  M/M/infinity queue with finite arrival rate has utilization zero (lines 6206-6209).
- Conditions: stable queue, mu > lambda, "it will not keep growing forever, and ... whenever it is busy, eventually it
  will reach the state where the system is empty" (lines 6214-6216); L arbitrarily long so edge effects vanish.
- Cannot do: none stated.
- Depends on: Q1-13 (second derivation).
- Place: s.3.2, pp.107-108, eqs 266-267, lines 6197-6258; s.3.3 lines 6369-6394.

## Q1-13. Little's formula: mean number present equals arrival rate times mean time inside (X-340 Zukerman, D1, D2)
- What it is: in steady state the mean number in any system equals the arrival rate into it times the mean time each
  item spends in it; applied to the whole system, to the waiting line only, or to the server alone.
- Law: "E[Q] = lambda E[D]" (268); "E[N_Q] = lambda E[W_Q]" (269); E[Q] = E[N_Q] + lambda/mu and E[D] = E[W_Q] + 1/mu
  (277, 278). Graphical proof: Q(t) = A(t) - D(t); E[Q] = (1/L) integral_0^L Q(t) dt = (A(L)/L)(1/A(L)) sum D_i =
  lambda E[D] (270-275). Blocking in a G/G/1/k queue from Little on the server: U^ = lambda (1 - P_b) mu^-1 (279), so
  "P_b = 1 - U^/rho" (280); as k goes to infinity U^ = rho and P_b = 0.
- Sizes: Homework 3.3: a k-server system always holding N customers (N > k), each leaving customer replaced at once:
  lambda = k mu and E[D] = N/(k mu) (lines 6624-6666). Homework 3.4: M/G/1/2, one packet per millisecond, mean service
  one millisecond, E[N_Q] = 0.2: pi_2 = 0.2, and by PASTA the blocking probability is 0.2 (lines 6668-6685).
- Conditions: "the system must be in steady state"; otherwise "applicable to almost any queueing system ... more than
  one queue, more than one server, the order does not need to be FIFO, the arrivals do not need to follow a Poisson
  process and the service time does not need to be exponential" (lines 6360-6367). The proof uses a stable queue that
  empties arbitrarily often in [0, L], so A(L) = D(L).
- Cannot do: none stated beyond the steady-state condition.
- Depends on: Q1-12 for the conventions; Q1-16 for Homework 3.4.
- Place: s.3.3, pp.108-111, eqs 268-280, lines 6260-6422; s.3.8 Homeworks 3.3 and 3.4, lines 6624-6685.

## Q1-14. Delay, loss and delay-loss systems; work conservation (X-340 Zukerman, D1, D2)
- What it is: a system under congestion saves resources either by making arrivals wait (delay system: infinite
  buffer, or processor sharing that stretches service) or by rejecting them (loss system: an arrival that finds all
  servers busy "is blocked and cleared"); a finite buffer gives both (delay-loss). Infinite servers give neither. A
  system is work conservative "if a server is never idle whenever there is still work to be done".
- Law: holding time in a loss system h = E[S] = 1/mu (line 6441).
- Sizes: none stated.
- Conditions: M/M/1 and M/M/1/7 are work conservative; "a stable M/M/3 is not work conservative because a server can
  be idle while there are customers served by other servers" (lines 6578-6582).
- Cannot do: none stated.
- Depends on: none.
- Place: s.3.4, pp.111-112, lines 6424-6454; s.3.7, p.114, lines 6576-6582.

## Q1-15. Traffic in erlangs; offered and carried traffic (X-340 Zukerman, D1, D2)
- What it is: the load offered to a system is the arrival rate times the mean service time, the mean number of
  servers the load needs; the part carried is what is admitted; volume is intensity times period.
- Law: A = lambda/mu = lambda h [erlangs]; total A = sum_i A_i over N users; traffic volume = traffic intensity x time
  period; V_T = A T = a_T h; "[offered traffic](1 - P_b) = [carried traffic]" (line 6559); where no blocking occurs
  P_b = 0 and offered equals carried.
- Sizes: Homework 3.1: 100 users, one call per hour each, 3-minute calls: A_i = 3/60 = 1/20 erlang, total 5 erlangs
  (lines 6496-6508). Three hours, 120 calls of mean 3 minutes: 360 call-minutes = 6 erlang-hours; intensity 6/3 = 2
  erlangs (lines 6538-6542). One erlang can be "one server continuously busy, or ... two servers each of which is busy
  50% of the time" (lines 6482-6483).
- Conditions: the term traffic intensity is kept, in this book, to a single server with an infinite buffer, where it
  equals rho = lambda/mu (lines 6572-6574).
- Cannot do: none stated.
- Depends on: none.
- Place: s.3.5-3.6, pp.112-114, lines 6457-6574.

## Q1-16. PASTA: Poisson arrivals see time averages (X-340 Zukerman, D1, D2)
- What it is: customers arriving in a Poisson stream find the number in the system distributed as its steady-state
  distribution, the same as an independent Poisson inspector would see.
- Law: A_k(t) = lim_{dt->0} P[Q(t) = k | an arrival occurs within (t, t + dt)] = P[Q(t) = k] (281).
- Sizes: Homework 3.4 (in Q1-13): blocking probability 0.2 read off the time-average pi_2.
- Conditions: Poisson arrivals and "arrivals after time t are independent of the queue size at time t". Fails when
  service "must always terminate before the next arrival": then "the arrivals always see an empty queue" while an
  independent arrival does not (lines 6595-6602).
- Cannot do: see conditions.
- Depends on: none.
- Place: s.3.8, pp.114-115, eq 281, lines 6584-6623.

## Q1-17. From bit rate to service rate, utilization and throughput (X-340 Zukerman, D1, D2)
- What it is: a server's capacity given in bits per second becomes a service rate in items per second by dividing by
  the mean item size; with blocking, the utilization and throughput follow from the admitted share of arrivals.
- Law: service rate = link bit rate / mean item size in bits; utilization (Little on the server) = lambda (1 -
  P_b)/mu; throughput = lambda (1 - P_b).
- Sizes: 20 MB messages on an 8 Gb/s link: 160 x 10^6 bits, 8 x 10^9 / 160 x 10^6 = 50 messages per second (lines
  6694-6701). Homework 3.5: one job per second, mean 0.1 GB (0.8 Gb), server 1 Gb/s, FIFO, 2% blocked: arriving bit
  rate 0.8 Gb/s, service rate 1/0.8 = 1.25 jobs per second, utilization 1 x (1 - 0.02)/1.25 = 0.784, throughput 0.98
  jobs per second or 0.784 Gb/s (lines 6703-6728). "the service rate is the capacity of the server to render service
  and the throughput is the actual output" (lines 6710-6712).
- Conditions: limited buffer, blocked jobs cleared.
- Cannot do: none stated.
- Depends on: Q1-13, Q1-15.
- Place: s.3.9, pp.116-117, lines 6687-6728. (s.3.10, lines 6730-6743: the book's plan of models; Markovian queues
  are continuous-time Markov chains because the time to the next event "is a competition between various exponential
  random variables".)

- Ch. 6 M/M/1 (lines 7380-8334): read whole (Q1-18 to Q1-26). The station law of which the Jackson network
  distribution is a product (account D1, D2).

## Q1-18. The M/M/1 station: queue size, delay and their distributions (X-340 Zukerman, D1, D2)
- What it is: (Gallager's form is Q1-1.) Poisson arrivals at rate lambda, exponential service at rate mu, one server,
  infinite buffer: a birth-and-death chain whose global balance reduces to detailed balance, so the queue is
  reversible; the number present is geometric, an arriving customer waits a geometric number of exponential phases,
  so its total delay is exponential.
- Law: global balance pi_i(lambda + mu) = pi_{i+1} mu + pi_{i-1} lambda (295); detailed balance pi_i lambda =
  pi_{i+1} mu (297); pi_i = rho^i (1 - rho) (299); E[Q] = rho/(1 - rho) (300); E[N_Q] = rho^2/(1 - rho) (302); E[D] =
  1/(mu - lambda) (303); E[W_Q] = rho/(mu - lambda) (304); rho also equals E[W_Q]/E[D] ("Credit: Ivanovich", line
  7593); Z-transform Pi(z) = (1 - rho)/(1 - rho z) (307); number of phases seen by an arrival geometric with mean
  1/(1 - rho); delay density f_D(x) = (mu - lambda) e^-(mu - lambda) x for x >= 0 (310); P(W_Q > t) = rho
  e^-(mu - lambda) t (lines 7731-7755; the factor rho is lost in the plain copy at line 7755 and restored from (311));
  Var[D] = 1/(mu - lambda)^2 = 1/(mu^2 (1 - rho)^2) (312).
- Sizes: none stated (formulas only in s.6.1-6.6).
- Conditions: stability mu > lambda (rho < 1); arrivals independent of service; PASTA for the delay distribution.
- Cannot do: none stated.
- Depends on: Q1-10, Q1-12, Q1-13, Q1-16.
- Place: s.6 intro and 6.1-6.4, 6.6, pp.130-136, eqs 295-312, lines 7380-7631 and 7680-7763.

## Q1-19. Delay of the customers that had to wait (X-340 Zukerman, D1, D2)
- What it is: only a share rho of arrivals find the server busy; their mean wait, taken over the delayed customers
  alone, is longer than the mean over all.
- Law: E[W^_Q] = E[N_Q]/(lambda rho) = 1/(mu - lambda); E[D^] = 1/(mu - lambda) + 1/mu; check by iterated
  expectation: E[D] = (1 - rho)(1/mu) + rho (1/(mu - lambda) + 1/mu) = 1/(mu - lambda) (lines 7652-7672).
- Sizes: none stated.
- Conditions: arrival rate of delayed customers is lambda rho (line 7653).
- Cannot do: none stated.
- Depends on: Q1-13, Q1-18.
- Place: s.6.5, pp.134-135, lines 7632-7678.

## Q1-20. The departure stream of a stable M/M/1 station is Poisson, only in steady state (X-340 Zukerman, D1, D2)
- What it is: (Gallager's form is Q1-4.) By reversibility the departures of the forward process are the arrivals of
  the backward one, so in steady state they form a Poisson stream of rate lambda, independent of the number left
  behind; and leaving customers see the time-average queue.
- Law: inter-departure density f_D(t) = rho mu e^-mu t + (1 - rho) f_U(t) (313), with f_U(t) = (lambda mu/(mu -
  lambda))(e^-lambda t - e^-mu t), giving f_D(t) = lambda e^-lambda t (315). P(d = 1) = (1 - rho) 0 + rho mu delta +
  o(delta) = lambda delta + o(delta) (lines 7832-7842). D_k(t) = P[Q(t) = k] for the queue seen just after a departure
  (316).
- Sizes: none stated.
- Conditions: "In steady-state, the departure process of a stable M/M/1, where rho < 1, is a Poisson process with
  parameter lambda" (lines 7769-7771). Homework 6.8: starting empty at time 0, the number departing in (0, t) "is, in
  most cases, not Poisson with parameter lambda t" (lines 7844-7852): the result needs steady state.
- Cannot do: see conditions (transient period).
- Depends on: Q1-10, Q1-16, Q1-18.
- Place: s.6.7, pp.137-139, eqs 313-316, Homeworks 6.7-6.9, lines 7766-7887.

## Q1-21. The busy period of M/M/1 equals the mean delay of one customer (X-340 Zukerman, D1, D2)
- What it is: busy and idle periods alternate; the busy share is rho and the idle period is the wait for the next
  arrival, so the mean busy period follows; it equals the mean delay, shown by comparing FIFO with preemptive LIFO,
  whose queue-size processes are the same.
- Law: E[T_B]/(E[T_B] + E[T_I]) = rho, E[T_I] = 1/lambda (317), so E[T_B] = 1/(mu - lambda) for mu > lambda (318).
- Sizes: none stated.
- Conditions: stability mu > lambda. The LIFO argument: under preemptive LIFO "the delay of a customer that arrives at
  an empty queue is equal to its own busy period" and the delay is independent of the queue found (lines 7926-7942).
- Cannot do: none stated.
- Depends on: Q1-12, Q1-13, Q1-18.
- Place: s.6.8, pp.139-140, eqs 317-318, lines 7889-7954.

## Q1-22. Dimensioning a station for a required mean delay (X-340 Zukerman, D1, D2)
- What it is: given the demand and a required mean delay, the cheapest service rate that meets it; or, given the
  service rate, the largest arrival rate it can take; no rate can meet a delay shorter than one service time.
- Law: mu* = lambda + 1/E[D]_R (319) ("Any service rate mu, so that mu < mu* will violate the mean delay
  requirement, and any ... mu > mu* will be unnecessarily too expensive"); feasibility for the second problem 1/mu <=
  E[D]_R (320); then lambda* = (mu E[D]_R - 1)/E[D]_R (line 8005).
- Sizes: none stated.
- Conditions: M/M/1 conditions (single server, Poisson arrivals, exponential service). If (320) fails "no feasible
  solution exists" (lines 7993-7995).
- Cannot do: see conditions.
- Depends on: Q1-18.
- Place: s.6.9, pp.140-141, eqs 319-320, lines 7956-8012.

## Q1-23. At constant delay, a faster server runs nearer full utilization (X-340 Zukerman, D1, D2)
- What it is: utilization is the ratio lambda/mu but mean delay depends on the difference mu - lambda; keeping the
  difference fixed while both rates grow keeps the delay fixed and drives utilization to one.
- Law: (mu - lambda)E[D] = 1, so rho = 1 - 1/(mu E[D]) (lines 8024-8034); "for constant E[D], rho approaches one as mu
  (and also lambda) approaches infinity"; E[D] = 1/(mu(1 - rho)), so for fixed rho and large mu the delay is
  arbitrarily small (lines 8036-8042).
- Sizes: Homework 6.13: Poisson packets at 2000 per millisecond (2 x 10^6/s), exponential size mean 625 bytes, one
  10.5 Gb/s link: mu = 10.5 x 10^9/(625 x 8) = 2.1 x 10^6 packets/s, rho = 0.952, E[Q] = 20 packets, E[D] = 10^-5 s;
  "The delay is very small even if the utilization is high because of the high bit-rate" (lines 8044-8069).
- Conditions: M/M/1; FCFS; very large buffer; steady state.
- Cannot do: none stated.
- Depends on: Q1-17, Q1-18.
- Place: s.6.10, pp.141-142, lines 8014-8069.

## Q1-24. Multiplexing: one fast server for N streams needs less than N times the capacity (X-340 Zukerman, D1, D2)
- What it is: queue-size statistics depend only on rho; delay depends on the spare capacity mu - lambda. Merging N
  Poisson streams on one server that keeps the same spare capacity meets the same delay with less total capacity than
  N separate servers; the saving is a share of the idle time of each separate server.
- Law: scaling lambda to N lambda and mu to N mu keeps the queue but divides delay by N: 1/[N(mu - lambda)]; same delay
  needs mu* - N lambda = mu - lambda (321), mu* = mu + (N - 1) lambda (322) < N mu; multiplexing gain M_mg = (N mu -
  mu*)/(N mu) (323) = ((N - 1)/N)(1 - rho) (324). TDMA versus full multiplexing: E[Q_TDMA] = rho^/(1 - rho^) (325),
  E[D_TDMA] = 1/(mu^ - lambda^) (326), E[Q_FMUX] = E[Q_TDMA] (327), E[D_FMUX] = E[D_TDMA]/N (328); for TDMA's delay
  FMUX needs only mu^ + (N - 1) lambda^ (line 8203).
- Sizes: N = 2: "half of the server idle time ... can be gained back" with mu* = mu + lambda (lines 8136-8144). The
  four messages: gain positive for N > 1, rises with N, bounded above by 1 - rho, approaches 1 - rho as N goes to
  infinity (lines 8146-8152); rho near 1 leaves little gain, low rho under strict delay leaves much (lines 8154-8158).
  Homework 6.14: 100 users, 1 Mb/s each, 1 kbit packets (1000 packets/s each), 50 ms mean delay: TDMA mu^ = 1020
  packets/s per user, 102,000 packets/s or 102 Mb/s in all; FMUX 100,020 packets/s or 100.02 Mb/s; saving 1.98 Mb/s
  (lines 8205-8221).
- Conditions: M/M/1 assumptions on each stream and on the merged server (Poisson, exponential sizes, infinite
  buffer); delay-related QoS just met before merging.
- Cannot do: none stated.
- Depends on: Q1-18, Q1-22.
- Place: s.6.11, pp.142-145, eqs 321-328, lines 8071-8221.

## Q1-25. Dimensioning for a delay percentile (X-340 Zukerman, D1, D2)
- What it is: requiring that no more than a share alpha of items wait longer than t, using the exponential delay
  distribution of M/M/1; a minimal service rate for a given load, or a maximal load for a given rate, which may not
  exist because delay includes service.
- Law: P(D > t) = e^-(mu - lambda) t <= alpha; mu* = lambda - ln(alpha)/t; feasible only if mu > -ln(alpha)/t (the
  probability that the service time alone exceeds t is below alpha); then lambda* = ln(alpha)/t + mu (lines
  8229-8264).
- Sizes: the example requirement "no more than 1% of the packets will experience over 100-millisecond delay" (lines
  8227-8228).
- Conditions: M/M/1; "for certain parameter values, even if the arrival rate is very low, the delay requirements
  cannot be met" (lines 8243-8246).
- Cannot do: see conditions.
- Depends on: Q1-18.
- Place: s.6.12, pp.145-146, lines 8223-8265.

## Q1-26. Simulating the station as a random walk sampled at arrival points (X-340 Zukerman, D1, D2)
- What it is: when only queue-size statistics or blocking are wanted, the chain's moves are simulated without time:
  each step is an arrival with probability lambda/(lambda + I(Q) mu), and the queue is recorded just before each
  arrival (a PASTA point).
- Law: step 1: if R(01) <= lambda/(lambda + I(Q) mu), then N = N + 1, E^(Q) = [(N - 1)E^(Q) + Q]/N, Q = Q + 1; else
  Q = Q - 1; step 2: repeat until N = MAXN (lines 8292-8296).
- Sizes: none stated.
- Conditions: the measurement is taken before Q = Q + 1; recording after arrival "violate[s] the PASTA principle" and
  never sees Q = 0 (lines 8305-8309). Recording just after departures also sees time averages, by reversibility (lines
  8322-8325).
- Cannot do: not for measures "associated with times (such as delay distribution)" (lines 8270-8271).
- Depends on: Q1-16, Q1-20.
- Place: s.6.13, pp.146-147, lines 8267-8332.

- Ch. 7 M/M/infinity (lines 8335-8602): infinite servers, Poisson number in system, insensitivity, a multi-access
  application. No waiting and no returns; outside; headings only.
- Ch. 8 M/M/k/k and extensions (lines 8603-9967): Erlang B loss formula E_k(A), its recursion, bounds, dimensioning,
  critical loading, many classes, preemptive priorities, overflow traffic, non-Poisson input. Single-station loss
  systems; outside; headings only (its E_k(A) is used in Q1-27 and Q1-30 as the text uses it).
- Ch. 9 M/M/k (lines 9968-10282): read whole (Q1-27 to Q1-29). The multi-server station of the network extension
  (account D1, D2: "M/M/m keeps the product form"; Gallager Exercise 6.24, Q1-9).

## Q1-27. The k-server station: steady state and Erlang C, the chance all servers are busy (X-340 Zukerman, D1, D2)
- What it is: (Gallager's form is Q1-2.) k exponential servers fed from one infinite queue; arrivals wait only when
  all k are busy; the probability of that is the Erlang C formula, always at least the Erlang B loss probability of
  the same load.
- Law: A = lambda/mu, stability lambda < k mu (A < k); pi_n = A^n pi_0/n! for n < k (371); pi_n = A^n pi_0/(k! k^(n-k))
  for n >= k (372); pi_0 = [sum_{n=0}^{k-1} A^n/n! + (A^k/k!)(k/(k - A))]^-1 (373); C_k(A) = sum_{n>=k} pi_n =
  (A^k/k!)(k/(k - A)) pi_0 (374); C_k(A) = k E_k(A)/(k - A[1 - E_k(A)]) (375); C_k(A) >= E_k(A); 1/C_k(A) = 1/E_k(A) -
  1/E_{k-1}(A) (376).
- Sizes: table (lines 10052-10064), A, k, E_k(A), C_k(A): 20, 30, 0.0085, 0.025; 100, 117, 0.0098, 0.064; 500, 527,
  0.0095, 0.158; 1000, 1029, 0.0099, 0.262; 5000, 5010, 0.0100, 0.835; 10000, 9970, 0.0099, unstable. "We can observe
  the significant difference between C_k(A) and E_k(A) as the ratio A/k increases. Clearly, when A/k > 1, the M/M/k
  queue is unstable" (lines 10049-10050).
- Conditions: Poisson arrivals, exponential service independent of arrivals, infinite buffer, A < k.
- Cannot do: none stated.
- Depends on: Erlang B E_k(A) (ch. 8, eq. 344, not read); Q1-10.
- Place: s.9.1-9.2, pp.178-179, eqs 371-376, lines 9968-10067.

## Q1-28. Queue, waiting time and delay factor of the k-server station (X-340 Zukerman, D1, D2)
- What it is: once all servers are busy the station behaves as an M/M/1 queue with service rate k mu; mean waiting is
  the chance of having to wait divided by the spare capacity.
- Law: E[N_s] = lambda/mu = A (379); E[N_Q | Q >= k] = (A/k)/(1 - A/k) = A/(k - A); E[N_Q] = C_k(A) A/(k - A) (381);
  E[Q] = C_k(A) A/(k - A) + A (382); E[W_Q] = C_k(A)/(mu k - lambda) (383): "the ratio between the probability of
  having all servers busy and the spare capacity of the system"; E[D] = C_k(A)/(mu k - lambda) + 1/mu (384); delay
  factor DF = E[W_Q]/(1/mu) = C_k(A)/(k - A) (385); delayed customers: E[W^_Q] = 1/(k mu - lambda), E[D^] = 1/(k mu -
  lambda) + 1/mu (s.9.4); utilization U^ = E[N_s]/k = A/k (386). M/M/2 (Homework 9.9): pi_0 = (2 - A)/(2 + A), C_2(A) =
  A^2/(2 + A), E[Q] = 4A/(4 - A^2).
- Sizes: none stated beyond the table in Q1-27.
- Conditions: no losses (so the arrival rate into the servers is lambda); A < k. The delay factor is used where "users
  that require long service time may be willing to wait a long time in the queue in direct proportion to the service
  time" (lines 10174-10176).
- Cannot do: none stated.
- Depends on: Q1-13, Q1-18, Q1-27.
- Place: s.9.3, 9.4, 9.6, pp.180-183, eqs 377-386, Homework 9.9, lines 10070-10206, 10217-10259.

## Q1-29. Choosing the number of servers; half the load does not need half the servers (X-340 Zukerman, D1, D2)
- What it is: for a given load A, the smallest k that keeps C_k(A), the mean delay or the delay factor under a bound,
  found by stepping k since C_k(A) falls as k rises; the exercise shows that a smaller unit at the same standard needs
  more than its proportional share of servers.
- Law: none beyond (375) and (384); "the value of C_k(A) decreases as k increases" (lines 10209-10215).
- Sizes: Homework 9.10: ICU stay exponential, mean 2.5 days; Hospital 1 one patient per day, Hospital 2 two per day
  with 10 beds; Hospital 1's management thinks 5 beds are enough "because they think that if they have half the
  traffic load they need half the number of beds"; asked: mean delay and C_k for both, beds for Hospital 1 at Hospital
  2's C_k, and beds for lambda_1 = 4, 8, 16, 32, 64 per day, with the hint that "as n grows with lambda_1, n - lambda_1
  approaches C sqrt(n)" (the root sign and lambda are lost in the plain copy at line 10279 and restored here; the hint points to reference [52]) (lines 10260-10280). No answers
  given.
- Conditions: M/M/k model.
- Cannot do: none stated.
- Depends on: Q1-27, Q1-28.
- Place: s.9.5, p.182, lines 10207-10215; Homeworks 9.8 and 9.10, lines 10226-10280.

- Ch. 10 Engset loss formula (lines 10283-10628): blocking with a finite number of sources, its recursion,
  insensitivity, load definitions and limits. Single-station loss with finite sources; outside; headings only.
- Ch. 11 State dependent SSQ (lines 10629-10762): read whole (Q1-30). Stations whose rates depend on the number
  present, the form that keeps the network product form (account D1, D2, Gallager 6.75-6.76).

## Q1-30. A station whose arrival and service rates depend on how many are present (X-340 Zukerman, D1, D2)
- What it is: a single-server Markovian queue limited to k customers in which "capacity is added (service rate
  increases) and/or traffic is throttled back as queue size increases"; a birth-and-death process solved by a
  recursion; the share of time full is not the share of arrivals lost unless the arrival rate is constant.
- Law: steady state 0 = -lambda_0 pi_0 + mu_1 pi_1 (407), 0 = lambda_{i-1} pi_{i-1} - pi_i(lambda_i + mu_i) +
  pi_{i+1} mu_{i+1} (408), which reduce to pi_i = rho_i pi_{i-1} (411) with rho_i = lambda_{i-1}/mu_i (412); pi_i =
  rho_i rho_{i-1} ... rho_1 pi_0, rho_0 = 1. Blocking: P_b = lambda_k pi_k / sum_{i=0}^k lambda_i pi_i (413); if
  lambda_i = lambda for all i, P_b = pi_k.
- Sizes: Homework 11.2: buffer k = 200, rates of the reader's choice, solved by successive substitution and by a
  standard method, compared with simulation for results and computation time (lines 10751-10760).
- Conditions: when the number present changes during a service, "the remaining service time changes to exponentially
  distributed with parameter mu_j" (lines 10640-10643). PASTA "does not apply here since the arrival process is not
  Poisson"; with lambda_k = 0 no losses occur though pi_k > 0 (lines 10729-10748).
- Cannot do: see conditions.
- Depends on: Q1-10, Q1-11 (successive substitution), Q1-16.
- Place: ch. 11, pp.191-193, eqs 407-413, lines 10629-10760.

- Ch. 12 Queueing models with finite buffers (lines 10763-11841): D/D/1/N, a single large burst, M/M/1/N, M/M/k/N,
  MMPP(2)/M/1/N, M/Em/1/N, saturated queues. Single stations with finite buffers; outside; headings only.
- Ch. 13 Processor sharing (lines 11842-12371): M/M/1-PS and insensitivity. Service discipline of one station;
  outside; headings only.
- Ch. 14 Multi-service loss model (lines 12372-13171): several classes sharing k circuits, product-form and
  reversibility criteria, computation, critical loading. Single shared resource with loss; outside; headings only.
- Ch. 15 Discrete-time queue (lines 13172-13323): outside; heading only.
- Ch. 16 M/G/1 and extensions (lines 13324-14118): Pollaczek-Khinchine formula, M/M/1 and M/D/1, busy period,
  M/G/1-LIFO, m priority classes, non-preemptive and preemptive-resume priorities. Single stations with general
  service and priorities; outside; headings only.
- Ch. 17 Kingman's formula (lines 14119-14158): an approximation for the G/G/1 single station; outside; heading
  only.
- Ch. 18 Queues with general input (lines 14159-14411): Reich's formula, queue size versus virtual waiting time,
  overflow probability as a QoS measure. Single station; outside; headings only.
- Ch. 19 Multi-access modelling (lines 14412-14844): ALOHA, random-access channel, binary exponential backoff.
  Shared-channel access; outside; headings only.
- Ch. 20 opening (lines 14845-14863): read. Open networks admit outside customers who "obtain service from a
  required number of queueing systems, which may be different for different customers, and may include service
  repetitions in some queues"; closed networks keep the same customers forever; the chapter treats open networks only.
- 20.2 and 20.3 (lines 15254-15488): read whole (Q1-31, Q1-32).
- Ch. 21 Stochastic processes as traffic models (lines 15489-15772): class O; not read. References (lines
  15773-16231): class R; not read.

## Q1-31. Blocking in a network of loss links: the reduced-load Erlang fixed point (X-340 Zukerman, D1, D2)
- What it is: in a circuit-switched network a call needs a free circuit on every link of its route; each link is
  treated as an independent M/M/k/k system whose offered load is the route traffic thinned by blocking on the route's
  other links; the link blockings and loads are solved together by iteration. The text names this approximation as the
  way finite buffers and losses are handled in networks (account D1, D2, "Reduced-Load Erlang Fixed-Point").
- Law: B_j = E_k(a_j) (520) (Erlang B); B(R) = 1 - prod_{i in L_R}(1 - B_i) (521); a_j(R) = A(R) prod_{i in L_R,
  i != j}(1 - B_i) for j in L_R, else 0 (522); a_j = sum_{R in R} a_j(R) (523). Iterate: start B_j = 0, compute
  (522), (523), (520), repeat until successive B values are "sufficiently close", then (521).
- Sizes: none stated.
- Conditions: assumptions "1. all the links are independent, 2. the arrival process of calls for each
  origin-destination pair is Poisson, and 3. the arrival process seen by each link is Poisson" (lines 15271-15275);
  the same k on every link for exposition; fixed routing, a rejected call "is lost and cleared"; alternate routing with
  overflow needs a similar fixed point (reference [48]). The equations are nonlinear because Erlang B is.
- Cannot do: none stated beyond the assumptions (no convergence guarantee is given).
- Depends on: Erlang B (ch. 8, not read); Q1-24's superposition of Poisson streams ("multiplexing of Poisson
  processes gives another Poisson process").
- Place: s.20.2, pp.279-281, eqs 520-523, lines 15254-15341.

## Q1-32. Simulating a network of loss stations with moves between them (X-340 Zukerman, D1, D2)
- What it is: a cellular network as N M/M/k/k cells with Poisson new calls, exponential holding times and exponential
  times to handover into a neighbouring cell; simulated as a Markov chain without time: each step draws whether the
  next event is an arrival, a departure or a handover from the competing total rates, then which cell, then (for a
  handover) which neighbour; a handover into a full cell is dropped.
- Law: P_arr = sum lambda(i) / [sum lambda(i) + sum Q(i) mu + sum Q(i) delta(i)]; P_dep = sum Q(i) mu / [same]; P_ho
  = sum Q(i) delta(i) / [same] (lines 15457-15470); cell of an arrival chosen by cumulative sum of lambda(j); of a
  departure by cumulative Q(j); of a handover by cumulative Q(j) delta(j); target by cumulative P(i, n) over Neib(i).
  Estimates P_B = sum N_b(i)/MAXN_a and P_D = sum N_d(i)/sum N_h(i) (lines 15412-15418).
- Sizes: Homework 21.3 (so numbered in the text): the 49-cell wrapped-around network of reference [124], inputs of the
  reader's choice (lines 15481-15486).
- Conditions: fixed channels k per cell; Poisson new calls; exponential holding and handover times.
- Cannot do: time-based measures are not produced (as Q1-26).
- Depends on: Q1-26, Q1-11 (the same 49-cell case is the curse-of-dimensionality example).
- Place: s.20.3, pp.281-283, lines 15344-15486.
