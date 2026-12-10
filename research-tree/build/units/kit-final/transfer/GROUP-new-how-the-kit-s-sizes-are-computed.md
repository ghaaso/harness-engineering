# Group new: how the kit's sizes are computed

1 blocks, from: S3a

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

