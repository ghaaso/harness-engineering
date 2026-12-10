
## The learning bank: queues with returns, stock and price, limits of control, patterns, judgment (groups 1, 3 to 7)

Gallager is `kit-redo-2026-12-07\kit\D-learning\D1-2-gallager-6262\mit6_262s11_chap06.txt`; "zukerman", "line_opt",
"probability", "shi_b", "shi_c", "boyd", "crilly", "limits" and "robperf" are the texts of the same folder's D1-2,
D4-6, D10, D9 and D15 sub-folders; "heuer", "azure-pipes", "azure-bulkhead", "google-recsys" and "gregg" are in
`kit-arch-2026-12-01\D\text\`; "ulrich" is the PDF in `...\D\raw\`, read through pdftotext (its line numbers are
those of that output).

### S3a-43. Stations to which work returns: the load on each, the product form, what the proof needs
- From: `FIELD-KIT-learning.md` A8-001 (Gallager s.6.7; Zukerman s.20.1), A8-002 (one station with feedback),
  A8-003 (closed network), A8-004 (several servers), A8-005 (the proof); `ACC-Q1` Q1-3 (Gallager l.1166-1364), Q1-4
  (l.1366-1428), Q1-5 (l.1430-1532), Q1-6 (l.1476-1523, 2244-2256, 2616-2647), Q1-9 (l.2587-2816), Q1-10 (Zukerman
  l.5393-5445, 5906-5988), Q1-20 (l.7766-7887).
- In the field: k stations with exponential service at rate mu_i; work from outside arrives at station j as a
  Poisson stream of rate r_j; work finished at i goes to j with probability Q_ij, and "a departure from node i can
  re-enter node i" [opened Gallager l.1585], or leaves. The choices of the next station are "IID, independent of
  the customer routing at other nodes, independent of all service times" [opened l.1594-1596]; the order of service
  "really makes no difference ... since the customers are statistically identical" [opened l.1604-1606]. Law
  [account; exercise 6.24, quoted in Q1-9, restates it]: the rate into each station solves lambda_j = r_j + sum
  over i of lambda_i Q_ij; with rho_j = lambda_j / mu_j < 1 everywhere the joint state is a product of
  single-station forms, p(m) = product of (1 - rho_i) rho_i^m_i; mean number rho_j / (1 - rho_j); mean time
  through the network (sum of the mean numbers) / (sum of the r_j). One station whose work returns with
  probability p: lambda = r / (1 - p); the same follows from one longer service, a geometric sum of passes
  (Zukerman, homework 20.1 [opened l.15066]). With returns the flows inside are not Poisson ("a burst of many
  feedback arrivals ... Clearly, this is not a Poisson process" [opened Zukerman l.14904]), yet the product form
  holds and the stream that leaves is Poisson, in steady state only (Q1-4, Q1-6, Q1-20). The argument for stations
  in a row fails as soon as there is "any cycle" (Q1-5). The proof guesses the process run backwards and checks it;
  it "verifies a guess; it does not produce one" (Q1-3, Q1-10). Several servers a station keep the form (A8-004,
  Q1-9). A closed network of M items depends only on relative loads; its constant is "tedious to calculate"
  (A8-003). Sizes (a worked case): outside rates 20 and 24 a second, total rates 100 and 80: the stations carry 2.3
  and 1.8 times what enters; a mean time of 100 ms through the network needs a service rate of 134.2 against 100
  for bare stability [opened Zukerman l.15236]. Cannot: a route that depends on how often an item has passed;
  finite room; the product form holds at one instant only.
- In the kit: `TRANSFER.md` group 7, point 4: the load on the check when failed places return.
- Law carried: lambda_check = r / (1 - f); for several stations (write, check, whole check) the traffic equations
  with Q_ij the measured shares of places going from i to j. Stations are the kit's slots of each kind, items the
  places, p the share f that fails a check.
- Condition carried: the load law is conservation of flow and holds whatever the arrivals. The forms for queue
  and time need Poisson arrivals, exponential service and routing without memory: the kit releases places in
  rounds, a program's check takes near-constant time, and "one or two tries, then discard" is routing by history,
  which is "outside the model". So the queue forms are a guide to shape, not a size.
- Size carried: 1.43 at f = 0.3 and 2 at f = 0.5 (the record's). From the worked case: holding a mean time took a
  third more service rate than stability alone.
- Group: 7
- Competes with, depends on: S3a-44, S3a-45 (the station laws it is a product of); S3a-47.
- Opened: Gallager l.1534-1638 whole; zukerman l.14904, 15066, 15236. The equations: account only.

### S3a-44. One station: everything grows as 1 / (1 - rho); sizing for a mean or a percentile
- From: `FIELD-KIT-learning.md` A8-010 (D5 mechanism 2); `ACC-Q1` Q1-1 (Gallager l.1049-1128), Q1-12 (Zukerman
  l.6197-6394), Q1-13 (l.6260-6685), Q1-15 (l.6457-6574), Q1-16 (l.6584-6623), Q1-17 (l.6687-6728), Q1-18
  (l.7380-7763), Q1-19 (l.7632-7678), Q1-21 (l.7889-7954), Q1-22 (l.7956-8012), Q1-23 (l.8014-8069), Q1-25
  (l.8223-8265).
- In the field: Poisson arrivals at rate lambda, one exponential server at rate mu, rho = lambda / mu < 1: the
  number present is geometric, (1 - rho) rho^i; mean number rho / (1 - rho); mean time 1 / (mu - lambda); mean
  wait rho / (mu - lambda); P(time > t) = e^-(mu - lambda)t; all "approach infinity as 1/(1 - rho)" (Q1-1, Q1-18;
  two texts, the same forms). The busy share of any stable single server is lambda / mu (Q1-12). Mean number =
  arrival rate x mean time, "applicable to almost any queueing system" in steady state (Q1-13). Poisson arrivals
  see the time average; not so when arrivals depend on the queue (Q1-16). Those who wait, wait 1 / (mu - lambda)
  (Q1-19); the busy period is 1 / (mu - lambda) (Q1-21). Sizing: for a required mean time D the least rate is
  mu* = lambda + 1 / D, and no rate meets a D below one service time (Q1-22); for "no more than a share alpha
  later than t", mu* = lambda - ln(alpha) / t (Q1-25). At a fixed mean time rho = 1 - 1 / (mu D) goes to one as
  the server grows faster: at rho = 0.952 a fast link still has a mean time of 10^-5 s (Q1-23). Carried work =
  offered work x (1 - blocked share); a capacity in bits becomes a service rate on division by the mean item
  size (Q1-15, Q1-17).
- In the kit: `TRANSFER.md` group 5: any stage that takes one at a time (a landing program, a whole check, the
  one hand on a spanning piece).
- Law carried: mean time at a serial stage 1 / (mu - lambda); for a target D, mu at least lambda + 1 / D. mu is one
  over the stage's time per item; lambda the places reaching it per unit of time, with S3a-43's factor.
- Condition carried: Poisson arrivals and exponential service are not the kit's (S3a-43). Little's formula and the
  busy share need steady state only; a job starts and ends empty, so they describe its long middle (the record
  says the same of group 5).
- Size carried: [mine, for illustration] 2 places a minute with f = 0.3 send 2.86 a minute to the check; a mean
  time of one minute at a single slot needs 3.86 checks a minute: a check of at most 15.5 s, the slot busy 74 %.
- Group: 5
- Competes with, depends on: S3a-45 (more slots in place of a faster one).
- Opened: account only (Q1-1 and Q1-18 are two readers' restorations of the same formulas from two texts).

### S3a-45. Several servers on one queue: the chance of waiting, the number of servers, what pooling saves
- From: `ACC-Q1` Q1-2 (Gallager l.1129-1164), Q1-24 (Zukerman l.8071-8221), Q1-27 (l.9968-10067), Q1-28
  (l.10070-10259), Q1-29 (l.10207-10280).
- In the field: with offered load A = lambda / mu on k servers (A < k), the chance that all are busy is C_k(A) =
  (A^k / k!)(k / (k - A)) pi_0, and the mean wait C_k(A) / (k mu - lambda), "the ratio between the probability of
  having all servers busy and the spare capacity of the system". Table (A, k, C): (20, 30, 0.025), (100, 117,
  0.064), (500, 527, 0.158), (1000, 1029, 0.262). Two servers: C_2(A) = A^2 / (2 + A). The number of servers is
  found by stepping k until the bound is met; an exercise sets the error "if they have half the traffic load they
  need half the number of beds", with the hint that the spare servers grow as the square root of the number (the
  root sign is the reader's restoration). Pooling (Q1-24): one server for N streams at the same mean time needs
  mu* = mu + (N - 1) lambda, less than N mu; the saving is ((N - 1) / N)(1 - rho) of the capacity, rising with N
  and never above 1 - rho; for two streams "half of the server idle time ... can be gained back"; 100 users need
  100.02 in place of 102 units.
- In the kit: `TRANSFER.md` group 7, point 4: how many check slots; one pool of slots or slots per area.
- Law carried: mean wait at the check = C_k(A) / (k mu - lambda), with A the check load in units of one slot.
- Condition carried: as S3a-44.
- Size carried: [mine] two slots: at A = 1, C = 1/3 and the mean wait is a third of a check; at A = 1.5, C = 0.64
  and the wait 1.3 checks. Four slots each half busy, pooled: 37.5 % of the capacity saved at the same mean time.
- Group: 7
- Competes with, depends on: S3a-53 (partitions give that saving up): list (d).
- Opened: account only.

### S3a-46. No room to wait, blocking, a server that slows as its queue grows, work that needs several things at once
- From: `ACC-Q1` Q1-7 (Gallager l.712-765), Q1-8 (l.2533-2548, 2817-2857), Q1-14 (Zukerman l.6424-6454,
  6576-6582), Q1-30 (l.10629-10760), Q1-31 (l.15254-15341).
- In the field: under congestion a system makes arrivals wait, or turns them away ("blocked and cleared"), or
  both (Q1-14, Q1-8). With rates that depend on the number present ("capacity is added ... and/or traffic is
  throttled back as queue size increases") pi_i = rho_i pi_(i-1), rho_i = lambda_(i-1) / mu_i; the share of
  arrivals lost is lambda_k pi_k / sum of lambda_i pi_i, which is not the share of time full unless arrivals are
  constant (Q1-30). A server that "becomes increasingly rattled and slow as the queue builds up" (rate 2^-i with i
  present): "the number of transitions per unit time goes to 0" and the process "can not be viewed as having any
  sort of steady state" (Q1-7). A call that needs a free circuit on every link of its route is blocked with
  1 - product of (1 - B_i); the links' loads are thinned by blocking elsewhere and the whole is solved by
  iteration, under the assumption that links are independent; no guarantee that it converges is given (Q1-31).
- In the kit: `TRANSFER.md` group 5 (admission, overload). Three carryings. Throttling starts as the queue grows
  is the state-dependent station, which keeps a steady state. A start that needs several things free at once (a
  slot, a check slot, room under the meter) is the route over several links. And [mine, by R1] a session that
  takes its queued items into one growing window is a server whose rate falls with the load it has taken on.
- Law carried: blocked share of starts = 1 - product over the needed resources of (1 - B_i); arrival rates lowered
  with the queue: pi_i = rho_i pi_(i-1).
- Condition carried: the third carrying is of the rate's direction only: the field's server slows with the number
  waiting, a session with the number already done. Independence of the resources: not known.
- Size carried: none.
- Group: 5
- Competes with, depends on: S3a-36 (release by pressure), S3a-53.
- Opened: account only.

### S3a-47. Where formulas stop: the size of the state space, simulation without time, where to sample
- From: `ACC-Q1` Q1-11 (Zukerman l.5811-5873), Q1-26 (l.8267-8332), Q1-32 (l.15344-15486).
- In the field: a network's state is a vector and the states multiply: 49 cells of 23 channels give 24^49 states,
  "computationally prohibitive"; successive substitution serves when the state space is "large but finite". For
  numbers present and for blocking, the chain is simulated without time: each step is an arrival with probability
  lambda / (lambda + I(Q) mu), and the queue is recorded just before each arrival; recording after it breaks the
  rule that arrivals see time averages and never sees an empty queue; the method gives no measure of time. For a
  network of loss stations: draw the kind of event from the competing total rates, then the station.
- In the kit: the runnable model of a design [record: the owner's ruling that a design is shown as stocks, flows
  and loops with a model that runs] and CLAUDE.md rule 7 (a parameter is computed).
- Law carried: sample the state at arrival instants (before the arrival is added) when arrivals are Poisson.
- Condition carried: the kit's arrivals are not Poisson (S3a-43), so even this sampling rule has to be checked in
  the model; an estimate from a simulation is an estimate [record: the owner's ruling].
- Size carried: none.
- Group: new: how the kit's sizes are computed
- Competes with, depends on: S3a-43 to S3a-46 (the closed forms), S3a-49.
- Opened: account only.

### S3a-48. A stage that fails and recovers; the stock held ahead of it; where buffer room goes
- From: `FIELD-KIT-learning.md` A8-008 (D4 mechanism 3), A8-009 (D5 mechanism 1), A8-011 (D5 mechanism 3).
- In the field: a machine goes down with probability p a step and comes back with r: it is up a share r / (r + p)
  and its mean rate is mu r / (r + p); steady state means "the probability distribution stops changing", not the
  system [opened probability l.698]. The hedging point: with surplus x (made minus asked for), "if x < Z, u = mu,
  if x = Z, u = d", nothing above Z, nothing while down [opened l.1562-1565]; the surplus then has density
  proportional to e^(bx) with b = r / d - p / (mu - d), which needs mu r / (r + p) > d; "if Z is changed, the
  distribution shifts without changing its shape" [opened l.2029]; "How do we choose Z?" is left open there
  [opened l.1574]. Buffers: twenty machines, each alone at 0.95, with no buffers make 0.487 a minute [opened
  line_opt l.1004]; a target of 0.88 needs total room 430, or 485 with one machine failing twice as often, or 523
  with one machine twice as long in repair at the same isolated rate [523 opened l.1023]; "Buffer space is needed
  most where buffer level variability is greatest!" [opened l.1288].
- In the kit: `TRANSFER.md` group 5, point 5 and its section 4.5 (Z as a stock of ready places and prepared starts
  held ahead of free slots).
- Law carried: hold Z ready places ahead of a stage that stalls; fill at full rate below Z, at the rate of use at
  Z. A steady stock needs (the preparing stage's rate) x (its share of time up) > the rate of use. mu is places
  prepared per unit of time, d places taken by slots, p and r how often and how long preparation stalls.
- Condition carried: exponential up and down times, continuous material, constant use: none shown for the kit. The
  text gives no Z.
- Size carried: [mine] the line's own figure: twenty stages in a row, each up 95 % of the time and with no stock
  between them, run at 0.487 against 0.95: about half the rate is lost to waits that stock between stages recovers;
  long stalls need more stock than frequent short ones at the same share of time up.
- Group: 5
- Competes with, depends on: `TRANSFER.md` group 2, point 3 (a prepared prefix lapses: stock that costs to hold).
- Opened: probability l.698, 1562-1565, 1574, 2029; line_opt l.1004, 1023, 1288.

### S3a-49. A target turned into a price; the price of a limit; the hard constraint swapped for an easy one
- From: `FIELD-KIT-learning.md` A8-007 (D4 mechanism 2), A8-012, A8-013, A8-014 (D10), A8-025 (D6 mechanism 1),
  A8-026 (D6 mechanism 2).
- In the field: maximise J(N) = A P(N) - costs subject to P(N) >= P^: solve without the target; if it is missed,
  raise A to A' and search on A' until P(N*(A')) = P^; this "is essentially finding the unique Lagrange
  multipliers" [opened shi_b l.514], A' - A being the target's price; worked: A = 1500 misses, A' = 4535.82 lands
  on the target [opened l.424]; of 739 random lines 98.92 % are within 6 % of a search over the surface [opened
  l.1111]. A second priced constraint: a part may not wait longer than a window, or it is "sent back to be cleaned
  again" [opened shi_c l.16]; by Little the window becomes mean stock <= window x rate, which bounds the average
  wait, not the longest; five cases by which constraints bind. The swap (A8-007): least room for a required rate
  is hard, since the search creeps along the constraint and "all steps will be small and there will be many
  iterations" [opened line_opt l.585]; the best rate at a fixed total room is easy, and a one-dimensional search
  on the total finishes it. The general law: with a constraint loosened by u, the best value is at least p*(0) -
  lambda* u; with a large multiplier and a tightened constraint the best value "is guaranteed to increase greatly"
  [opened boyd l.14476]; the multipliers "are exactly the local sensitivities" [opened l.14532]; a constraint that
  does not bind "can be tightened or loosened a small amount without affecting the optimal value" [opened
  l.14578]. A lower bound only; needs strong duality.
- In the kit: `TRANSFER.md` group 6, point 2 (a target per job) and its method, part 5.
- Law carried: a required pass share or time is met by raising the worth A given to a landed place in the
  unconstrained trade against tokens until the target holds; A' - A is what the target costs a place. The window:
  a prefix lapses five minutes after its last hit [record, Q4], so places waiting on it obey mean number <= 5
  minutes x the rate of use, and one past the window pays the prefix again.
- Condition carried: P monotone and concave in the sizes and a fast evaluator of P: the kit has no evaluator yet
  (S3a-47). The window law holds the average, not each place.
- Size carried: [mine] at 2 places a minute on one prefix, at most 10 waiting on average inside the window.
- Group: 6
- Competes with, depends on: S3a-47; `TRANSFER.md` section 5, row 9 (sizes recomputed or held).
- Opened: shi_b l.424, 514, 1111; shi_c l.16; line_opt l.585; boyd l.14476, 14532, 14578.

### S3a-50. What a loop on a late reading cannot do; where the reading is taken; how hard the loop can act
- From: `FIELD-KIT-learning.md` A8-027 (D15 a, mechanism 1), A8-029 (mechanism 3), A8-032 (mechanism 6).
- In the field: a designer has "a process with given sensors and actuators" or sensors, actuators and controller
  "designed simultaneously" [opened limits l.61]. A limit that comes from where one measures goes when one
  measures elsewhere (the vehicle steered backwards); delays "cannot generally be avoided by choice of sensor or
  actuator location" and "should be avoided by proper design of the system's computing and communications
  architecture" [opened l.289]. Bounds on the speed of a loop (crossover w, allowed phase lag phi of 30 to 90
  degrees): a delay tau gives w tau <= phi; a slow zero z gives w below about 0.6 z; an unstable mode p gives w
  above about 1.7 p; a mode and a delay together cannot be held by a stable controller if p tau >= 2. Of the same
  kind: "product development projects where the cost initially increases" [opened l.728]. Large signals: what the
  actuators can deliver bounds what can be countered (a tug "could not have helped" [opened l.1537]).
- In the kit: `TRANSFER.md` group 5, point 4 (the set point backed off from a window read with delay).
- Law carried: [mine] a loop that corrects the spend rate on a reading tau old acts no faster than once per 0.64
  tau to 1.9 tau (phi = 1.57 to 0.52 radians). A runaway that doubles in time T (p = 0.69 / T) can be held only if
  tau < 2 / p = 2.9 T. The delay goes only if tokens are counted where they are spent (the kit's own count per
  answer): that is the architecture's answer, not another place to read the meter. The loop's reach is the spend
  rate times the time it takes to stop the workers (the record's 4.2, K5).
- Condition carried: linear, time-invariant loops; not shown for the kit: orders of size only.
- Size carried: [mine] a reading ten minutes old: corrections no faster than every 6 to 19 minutes; a runaway is
  held only if it doubles more slowly than every 3.5 minutes.
- Group: 5
- Competes with, depends on: S3a-36, S3a-54.
- Opened: limits l.61, 289, 728, 1537. The bounds: account only.

### S3a-51. How far a design tuned on one case survives another
- From: `FIELD-KIT-learning.md` A8-033 (D15 b, mechanism 1), A8-034 (mechanism 2), A8-038 (limits of robust design).
- In the field: what is known to vary is swept: a controller designed at one mass, gear and speed, run over the
  range, shows that "a design based on a simple nominal model will give satisfactory control" [opened robperf
  l.124]; what is not modelled is bounded, not swept. Whether two plants are alike is judged with the loop closed:
  two with near-identical open responses give one stable and one unstable loop, distance 0.89 where "1.0 is as big
  as it can get" [opened l.476]; two that look unlike are 0.02 apart. "There is a limit to what can be achieved by
  robust design" [opened l.1637]: past it, settings are chosen by a measured signal that goes with the variation
  ("gain scheduling" [opened l.1644-1646]), with care that switches "do not create undesirable transients"
  [opened l.1649]; or tuned automatically.
- In the kit: `TRANSFER.md` section 4.5, D15 (b): a change is judged on whole jobs, not on a part's own figures.
- Law carried: none in numbers. As rules: sweep the kit's sizes over the kinds of job they will meet; where no one
  setting serves, choose the setting from a measured property of the job.
- Condition carried: linear models; the kit's "plant" is not one.
- Size carried: none.
- Group: 5
- Competes with, depends on: S3a-41 (the same question measured on agents); `TRANSFER.md` section 5, row 9.
- Opened: robperf l.124, 476, 1637, 1644-1649.

### S3a-52. Stages joined by queues: the rate, delivery more than once, what each stage must load
- From: `FIELD-KIT-learning.md` A8-040, A8-041 (D17 mechanism 2).
- In the field: "The filter, pipe, or shared resource with the lowest capacity limits that rate" [opened
  azure-pipes l.39]. A stage can send its result and fail before saying so: "Design each filter to be idempotent
  ... retrying an image-watermarking step shouldn't add another watermark" [opened l.53]; undoing is by recorded
  compensating actions, not one transaction [opened l.42]; "have producers slow down or pause when the pipeline
  can't keep up" [opened l.47]; "Matching data schemas alone don't make steps interchangeable" [opened l.31]; "If
  filters use external state ... Every filter has to load, operate, and persist that state, which adds overhead"
  [opened l.56]. Parallel instances and retries change the order. No sizes.
- In the kit: `TRANSFER.md` groups 1 and 8: stages of programs and one-request workers.
- Law carried: the job's rate is the least of the rates of its stages and of what they share.
- Condition carried: idempotence: a proposal landed twice changes nothing if landing is keyed by content (the
  record's group 6, point 6). The state every stage loads is, for a model stage, its prefix (R1).
- Size carried: none.
- Group: 1
- Competes with, depends on: S3a-36, S3a-54.
- Opened: azure-pipes l.31, 39, 42, 47, 53, 56.

### S3a-53. Partitions, so that one part's exhaustion does not take the rest
- From: `FIELD-KIT-learning.md` A8-042 (D17 mechanism 3).
- In the field: a consumer's resources are split by what they are for (a connection pool per called service): an
  unresponsive service otherwise holds connections until "the consumer can't send requests to any other services"
  [opened azure-bulkhead l.27]; with the split "it only affects the connection pool assigned for that service"
  [opened l.31]. Its cost: "less efficient use of resources" [opened l.59]. No sizes.
- In the kit: `TRANSFER.md` group 5: a share of slots or of the window per area or kind of place.
- Law carried: none in the text. [mine] its cost is the pooling saving given up: ((N - 1) / N)(1 - rho) (S3a-45).
- Condition carried: a failure that holds a resource without releasing it (in the kit: a looping redo, a hung
  check).
- Size carried: [mine] four equal partitions half busy: 37.5 % more capacity for the same mean wait.
- Group: 5
- Competes with, depends on: S3a-45: list (d).
- Opened: azure-bulkhead l.27, 31, 59.

### S3a-54. For every resource: its use, its queue, its errors
- From: `FIELD-KIT-learning.md` A8-044 (D17 mechanism 5).
- In the field: "For every resource, check utilization, saturation, and errors" [opened gregg l.90]; it starts
  from a list of resources (or a diagram with each link's maximum, which can show bottlenecks "before a single
  measurement has been taken" [opened l.121]); what cannot be read is written down as a "known unknown" [opened
  l.196]; use "beyond 70%" can hide bursts in an average [opened l.163]; any queueing and any non-zero error count
  are worth a look [opened l.166]; it "solves about 80% of server issues with 5% of the effort" [opened l.86];
  "the first one you find may be a problem but not the problem" [opened l.174]; caches are left out [opened l.116].
- In the kit: `TRANSFER.md` group 5, point 9. The list [mine]: worker slots, check slots, the landing program, the
  two meter windows, the machine's cores and memory, live cache entries.
- Law carried: none; three questions per resource and the threshold of 70 %.
- Condition carried: averages over an interval longer than the bursts hide them.
- Size carried: [record] the five-hour meter rose 43 points in ten minutes on 8 December: an average over the
  window does not show that.
- Group: 5
- Competes with, depends on: S3a-50.
- Opened: gregg l.86, 90, 116, 121, 163, 166, 174, 196.

### S3a-55. A judge that knows the outcome; estimates that stand on estimates; what counts as evidence of a cause
- From: `FIELD-KIT-learning.md` A8-019 (D7 mechanism 1), A8-020 (mechanism 2), A8-021 (mechanism 3).
- In the field: knowing that an outcome occurred "approximately doubles the perceived probability of that
  outcome" [opened heuer l.7283] (33.8 to 57.2 % [opened l.7273]); told of the bias and asked to compensate,
  subjects "could not do so" [opened l.7019]; 84 % later remembered higher estimates for what they believed had
  happened [opened l.7118]; a remedy proposed and not tested: "If the opposite outcome had occurred, would I have
  been surprised?" [opened l.7407]. "The least probable event in a scenario sets the upper limit" [opened l.6827]:
  three steps at 70 % give 34 %. Awareness of anchoring "is not an adequate antidote" [opened l.6633]; ranges
  meant to hold 98 % missed 40 to 50 % of the time. A witness right 80 % of the time against a base rate of 15 %:
  12/29, 41 % [opened l.6895]. Judging a relation needs all four cells of a two-by-two table; most judges used one.
- In the kit: `TRANSFER.md` group 3, point 3 (what makes a look independent): a look that has seen "the check
  passed", or the writer's reasoning, is a judge that knows the outcome. The agent field's own practice: judges
  blind to the outcome (S3a-10, S3a-13).
- Law carried: P(all steps) = product of the steps' chances, at most the least of them.
- Condition carried: people. Whether a model's look shifts in the same way when told the outcome is not in these
  texts: to be measured (list (e)).
- Size carried: [mine, a hypothesis] were a model's look to shift as people's do, a look told "the tests passed"
  would pass a faulty place about twice as often.
- Group: 3
- Competes with, depends on: S3a-15, S3a-9.
- Opened: heuer l.6633, 6827, 6895, 7019, 7118, 7273, 7283, 7407.

### S3a-56. An example shown narrows what is made; rugged spaces; how many variants
- From: `FIELD-KIT-learning.md` A8-015, A8-016, A8-017 (D9), A8-022 (D8 mechanism 1), A8-023 (D8 mechanism 2).
- In the field: fixation is "a restricted exploration of the design space due to an unconscious bias resulting
  from prior experiences, knowledge or assumptions" [opened crilly l.281]; designers shown an example repeated its
  features "even when participants received instructions to avoid repeating particular features" [opened l.138];
  its sources are prior solutions and "prior interpretations of the problem and prior methods" [opened l.296]; it
  sits at the problem, the goal, the process or the solution, in a part or the whole. Repetition is not always a
  fault: "persistence (which might be mistaken for fixation) can be important" [opened l.742]. No standard
  measure; students, about an hour, physical products. "Design spaces are rugged, meaning that incremental
  iterative improvement of a design is unlikely to result in finding a great solution. Better solutions are likely
  to be found in territory distant from the starting point" [opened ulrich l.884]. Variety against scale: 25,000
  units cost 737,000 as one shape and 826,000 as two [opened l.998]; in the book's illustration 1, 2, 5, 10
  variants give 1.44, 2.16, 2.24, 2.15 million: a best number near five; "the architecture of the product
  constrains the ways in which the product can be changed" [opened l.1084].
- In the kit: `TRANSFER.md` group 4, point 3 (variants that do not see each other's attempt) and point 2 (how
  many); the searches of S3a-37 are the same statement measured on agents (the archive against the latest only).
- Law carried: none in numbers from fixation; the best number of variants is an illustration, not a law.
- Condition carried: people. Whether a model shown an earlier attempt repeats its features against instruction is
  not measured in these texts; S3a-11 measured the opposite act, S3a-40 shows attempts on purpose.
- Size carried: none.
- Group: 4
- Competes with, depends on: S3a-39, S3a-40 (earlier attempts shown to the next): list (d).
- Opened: crilly l.138, 281, 296, 742; ulrich l.884, 998, 1084 (pdftotext output).
