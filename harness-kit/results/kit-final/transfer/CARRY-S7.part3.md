
### S7-14. The work cut by estimated load, and each worker given only the tree its region can need
- From: `FIELD-TREE-barnes-hut.md`: A9-069. `ACC-P14`: P14-38, P14-39, P14-40, P14-41, P14-43. `ACC-P15`: P15-1,
  P15-2, P15-3, P15-4, P15-6, P15-7, P15-8, P15-9, P15-22. `ACC-P17`: P17-75, P17-86, P17-87.
- In the field: "The basic problem in designing a parallel algorithm is the decision of 'who gets what data,
  when?'" (P15-22) [account]. Three steps: divide the bodies among processors; build in each a representation of
  the tree; each processor's bodies walk its own tree "exactly as in the sequential algorithm" (P14-38).
  **(1) The cut** [account]: space is halved again and again, each cut placed where the work below it is a share
  p of the whole, W(x_split) = p; a body's work is what it cost in the last step, good "to a few percent", so the
  cut is found no more finely than that; at the first step all bodies count alike (P14-39, P14-40). The work of
  building is not carried by the bodies, so p is corrected by the imbalance measured in the last step:
  p_new = p_old - l_old w, with w = 0.75 "chosen to prevent the percentile from oscillating", held to
  0.25 < p_new < 0.75, and back to the median when the directions of the cuts change (P14-41). The longest side
  is cut, and the direction changes only when another side is more than 20 % longer (P14-43, P15-1). Simpler
  forms: "order bodies as they would be encountered in a tree-walk, estimate the computational work required to
  calculate the force on each, and give each processor the job of computing forces for a contiguous block of
  bodies" (`text-treeguide.txt` lines 99 to 102) [opened]; leaves in the order of a space-filling curve with work
  sampled (P17-86); halves of equal count (P17-75). **(2) The locally essential tree** [account]: each processor
  holds only the part of the tree its region can need; without it "every processor would need to construct the
  entire BH tree" and large runs "would be impossible on distributed memory parallel computers" (P15-2). It is
  made in log2(N_proc) exchanges: queue what the other side may need, drop what this side never will and put a
  terminal summary cell in its place, exchange, merge (P15-4, P15-6, P15-9); five kinds of object and five flags
  keep this consistent (P15-8); the traffic is a few large blocks of fixed-size items (P15-7). "Sender decides
  what other processors need its parts, then sends these subsets" (P17-87). **(3) The test that decides**
  (Salmon 7.3, lines 5989 to 6067) [opened]: may any point of that region open this cell? "the correctness of the
  algorithm is assured if the DomainOpeningCriterion returns 'false-positives,' but no 'false-negatives'". A false
  positive leads "to unnecessary data communication, and memory usage"; after a false negative the processor
  "would try to inspect the descendants of the cell, which would not be available". The test has to answer
  before the cell is complete: "the geometry of the cell and the geometry of the domain are all that
  DomainOpeningCriterion can use". Under an opening rule that depends on the cell's contents this gives "a very
  large number of false-positives"; under an edge rule "there are no false-positive returns", because "the
  distance used by DomainOpeningCriterion is precisely the same as the distance used by the OpeningCriterion
  itself", and since a larger theta serves the same accuracy "the tree building overhead is much smaller ... both
  in terms of memory and cpu". **(4)** What is queued is sent "in [its] original form": an insert into something
  queued is made on a copy (P15-9) [account].
- In the kit: (1) how places are dealt to slots. (2) and (3) what a worker's prefix holds: the locally essential
  tree of its area, settled by a program before the round by a test that may give too much and may not give too
  little.
- Law carried: (1) W(x) = p, with p corrected by 0.75 times the last measured imbalance inside 0.25 to 0.75; the
  work of a place taken from the last job or round and trusted to a few per cent only. (3) A one-sided test on
  fixed attributes: for an area A and a node c, if any place of A could open c under the place's rule, c's
  children are given; otherwise c's summary. The cell's geometry becomes the map's facts about borders, fixed
  before the round; the cell's contents become what the round's work will change. This is the form of group 1's
  "neighbour's side given as fixed text" for the whole tree and not only for direct neighbours. (4) A summary
  that has been given out is not altered during the round.
- Condition carried: (3) is met if the opening rule uses fixed attributes (S7-2's edge form). A rule by content
  (S7-4) cannot be applied ahead without many false positives; the field uses each, for different work.
  One-sidedness: the kit's map is said to over-report, and a miss shows as a registered read of something not
  given. (1) rests on the next step resembling the last ("if any body's local particle density fluctuates
  rapidly then the time-step is much too large", P14-40): a job's second round resembles its first only if its
  places are of one kind. Not known.
- Size carried: the field's: w = 0.75; 0.25 to 0.75; 20 %; a few per cent. In the kit: the law of how much a
  worker must hold is in S7-15.
- Group: 1 (the cut, the margin) and 9 (a).
- Competes with, depends on: a cut by estimated work competes with group 1's cut by fixed equal borders (which
  needs no estimate); blocks dealt ahead compete with places pulled by free slots (group 5, point 3). Depends on
  S7-2.
- Opened: Salmon 5989 to 6067; `text-treeguide.txt` 94 to 102. The rest account only.

### S7-15. Overhead as a sum of parts, and the grain a worker needs
- From: `ACC-P15`: P15-10, P15-11, P15-12, P15-13, P15-15, P15-16, P15-17, P15-18, P15-19, P15-20, P15-30.
  `ACC-P16`: P16-32. `ACC-O6`: O6-14.
- In the field: the time of a step is that of the slowest processor. The overhead f = 1/E - 1 is a sum,
  f = f_imbal + f_cplx + f_comm + f_wait, each part a time over T_intrinsic = T_oneproc/N_proc (P15-10, eqs. 8.1
  to 8.16) [account]. T_oneproc cannot be run at the large sizes; it is built from a phase that is the same in
  parallel (the force evaluation after the build: "exactly identical" interactions and "absolutely no
  synchronization or communication") plus e N, e about 0.006 s (P15-12). Memory is split the same way: copies of
  the code, copied data, imbalance (P15-11). **Findings.** "Most of the overhead is due to processor
  synchronization and redundant calculations" (P14-10); communication is "about a factor of 10 smaller than
  other overheads" (P15-18) [account]. The cost of the parallel form is the copied data: "Tcplx = c Mcopy,
  c ~ 0.2 (sec/kbyte)", the three kinds of model falling on one line; "adding more processors of a fixed size
  will lead to a degradation of performance which grows very slowly (logarithmically) ... overhead decreases
  rapidly (as the -2/3 power) as a function of grain size" (Salmon, lines 7055 to 7113) [opened]. Waiting: "fwait
  will increase as the square of the logarithm of Nproc, but if the grain size increases with the number of
  processors fixed, then fwait will drop as the inverse of Ngrain", "if that trend continues to hold" (lines 7255
  to 7294) [opened]. Imbalance: "within a factor of a few times" a power of N_grain, "the best that one can hope
  for", since "Load balance can only be achieved by transferring discrete bodies"; the exponent is not legible in
  the copy and -1/2, the counting error of N_grain whole items, is the reading (lines 7413 to 7421) [opened];
  small above a grain of 100. **The natural grain:** a body uses N_int others, "approximately proportional to
  log8 N, with a constant of proportionality roughly of order 100"; memory M = m_a N_grain (1 + (N_int/N_grain)^(1/3))^3;
  "the 'natural' grain size for the algorithm is simply the value of Nint"; and of this model: its assumptions
  "are grossly inaccurate", it "is a very poor model", "Its sole utility is to motivate the existence of a
  natural grain-size" (lines 6846 to 6913) [opened]. Fitted instead: copied memory per body falls with a
  logarithmic slope of -2/3 in N_grain/(N_int log2 N_proc), "must be regarded as conjecture" (lines 6920 to 6930)
  [opened]. **The whole:** on 512 processors overhead under 35 % and a speed-up over 380; taking all overhead
  away would make the program "only ... about 35% faster"; the algorithm "has probably reached the point of
  diminishing returns" (P15-13, P15-20). Elsewhere: 25 of 32 (P15-30); 80 % at 16 cores, from synchronisation
  points "Most of [which] are not algorithmically required, but allow for a much easier implementation" (P16-32).
  "Testing on 8 or 64 processors often failed to illustrate the difficulties" of several hundred (P15-13). The
  guide's code counts its own phases, lists and interactions (O6-14) [account].
- In the kit: the measures efficiency and token count given parts. Per job, what is spent beyond one worker
  doing the same work once, split into: slots idle while the slowest finishes; work that exists only because of
  the cut (copies of prefixes, summaries, what is read again); what is moved between workers; waiting at shared
  steps.
- Law carried: f is the sum of the parts over T_intrinsic. T_intrinsic becomes the job's fresh tokens and output
  under no cut, which is the floor of group 6, point 2. M_copy becomes the tokens a worker reads that another
  worker also reads. The field found copied data and waiting to be the overhead and messages a tenth of either;
  R1 and Q6 say the same of sessions, where the window read again is the copied data. N_grain becomes the items
  of an area; N_int the outside items one place needs. The memory law reads: prefix ~ (the area's own text) x
  (1 + (N_int/N_grain)^(1/3))^3.
- Condition carried: a yardstick that is the same under any cut: the kit has one in the output tokens of landed
  places. The cube-root law is for three dimensions and, by its author, a poor model; it carries only as the
  existence of a natural grain and its meaning: an area smaller than what one of its places needs from outside
  is mostly copies. The imbalance law is for blocks dealt ahead, not for places pulled one at a time.
- Size carried: with the law as it stands [mine]: an area the size of N_int holds 8 times its own text; 8 N_int,
  3.4 times; 64 N_int, 1.95 times. The floor of imbalance for n places dealt to a slot, n^(-1/2): 50 % at 4, 10 %
  at 100 [mine]. N_int for code is not known (list e, 2).
- Group: new: measuring the result. It touches group 1 (the share s of its speed formula is these four parts)
  and group 6, point 2.
- Competes with, depends on: "larger grain lowers every overhead" competes with group 1's "more pieces than
  slots" and group 7's small pieces (list d, 4).
- Opened: Salmon 6846 to 6930, 7055 to 7113, 7255 to 7294, 7412 to 7421. The rest account only.

### S7-16. Errors that go together: what a redrawn cut removes and what it cannot
- From: `ACC-P16`: P16-1, P16-7, P16-8, P16-10, P16-11, P16-13, P16-14, P16-15, P16-16, P16-17.
- In the field (all [account]; Barnes 2026): "tree-code force errors are not statistically independent": the
  errors of the cells acting on one body go together, and so do those of neighbouring bodies, which "interact
  with similar sets of cells" (P16-7). A body's error is a walk "dominated by [its] largest steps"; the rule
  bounds each cell's relative error and "there is no corresponding bound on the absolute error". The net force on
  a whole system, which in truth is nothing, is "roughly an order of magnitude greater than [its] uncorrelated
  counterpart" sqrt(N) m da (P16-10); the net torque likewise for flattened systems (P16-11). Accuracy depends on
  where the system sits in the tree, with "sweet spots" and sweet orientations (P16-8). **The remedy:** the
  root's orientation, scale and offset drawn anew at random at every step. **Law:** "the error for a given
  particle may be split into two parts: a random part which depends on the tree CS, and a systematic part which
  is independent of the tree CS. Averaging suppresses the random part by a factor of Navg^(-1/2), but has no
  effect on the systematic part" (P16-13). **Sizes:** over 256 trees the errors are "about an order of magnitude
  smaller" for spheres and only 2 to 2.5 times for a disc and a group; "If systematic errors are comparable to
  random ones then tree averaging will provide limited benefits". **Condition:** it "depends critically on
  randomizing R, S, and T, with no correlation between timesteps. Holding these quantities fixed provides no
  benefit; it simply replaces one preferred CS with another" (P16-1). **Law of cost:** "CPU time is proportional
  to the number of averages, so errors scale like tcpu^(-1/2) at best. In contrast, changing theta yields errors
  which scale roughly as tcpu^(-1.4)", so it is "an inefficient way to improve force calculations for static
  systems" and offers "no advantages for a single force calculation; rather, the advantages accrue over multiple
  force calculations" (P16-15). In a run with one random tree a step the error of each step is no smaller and the
  energy is kept "by an order of magnitude" better, because the errors "decorrelate ... from one time-step to the
  next"; angular momentum to one part in 10^4 against 0.1 % (P16-16; preliminary, eight models). What stays:
  systems without symmetry keep a net force however many trees are averaged, since a cell's pull on a body and
  the body's on the cell are not equal (P16-14). "a general strategy in numerical calculation: don't reuse a
  single approximation if alternatives exist" (P16-17).
- In the kit: Q9 (how alike attempts fail) given a cause and a split: misses that come from the cut and the
  summaries a worker was given are shared by every worker given the same ones.
- Law carried: looks or variants made over cuts drawn independently lower the part of an additive error that
  belongs to the cut as M^(-1/2); the part common to any cut of the kind (what no summary of that thickness
  holds) stays. For looks that pass or fail, group 3's law of multiplying misses holds for the cut's part only.
  Cost: a repeat costs a whole attempt for a square-root gain, and a wider opening buys error as cost^(-1.4):
  the field's order is opening first, repeats after.
- Condition carried: draws that do not go together between repeats. The kit can draw another grouping of files
  into areas, another order, another offset; a prefix used again gives none of this. Over many jobs on one
  codebase the field's running case applies: a fixed cut repeats its misses job after job at the same places,
  and a cut drawn anew for each job spreads them; the gain there is in what builds up in the codebase and not in
  one job. Not known: the share of misses that belongs to the cut.
- Size carried: the field's: tenfold where the random part rules, 2 to 2.5 where it does not. In the kit: the
  split is a measurement: the misses of M attempts over one cut against M attempts over M cuts (list e, 7).
- Group: 3 and 4 (Q9).
- Competes with, depends on: a cut per variant is a prefix per variant, a write to the cache each time, against
  group 6's point 1 (a) and S7-6 (list d, 2). Competes with S7-9 and S7-4 for where accuracy is bought (list d,
  3).
- Opened: account only.

### S7-17. How the field measures accuracy
- From: `ACC-P15`: P15-23, P15-25, P15-26, P15-27, P15-28. `ACC-P16`: P16-12, P16-23, P16-24, P16-27, P16-44.
- In the field (all [account]): (a) A reference by the exact method: direct sums in double precision, and on a
  part where the whole is too dear (2^18 of 2^22 bodies), over five realisations of each case (P16-12). (b) The
  whole distribution and not a mean: "a single large force error has hardly any effect on the energy conservation
  but may seriously affect the validity of the simulation ... it is certainly better to consider the whole
  distribution of acceleration errors and pay particular attention to large-error outliers, than merely monitor
  an average"; the energy error is "an average over many force errors", about eta eps/sqrt(N) (P16-23). (c) The
  level to aim at is read off accepted practice by measuring it: rms of a few 10^-7 and a maximum ten times that
  (P16-24). (d) Two errors, of estimation (the bodies are a sample) and of approximation: "it is sufficient to
  reduce [the approximation error] well below the level of the estimation error"; at theta = 0.9 it adds "less
  than one per cent"; yet "the distribution of approximation errors is not normal, and the rms error ... may well
  underestimate the danger of using large theta", so no more than 0.7 is advised (P16-44). (e) A quantity kept by
  construction stops measuring: with forces that obey the third law exactly, momentum "does not reflect the true
  accumulated force errors", while otherwise its drift "is somewhat indicative of the accumulated effect"
  (P16-27; the entry's other part, where a series is centred, has no counterpart). (f) Paired runs: "the same
  set" of random numbers for every model, so that "systematic changes which would otherwise be overwhelmed by the
  random nature of the initial perturbations" show, and the same object is compared one to one (P15-23). (g) One
  thing at three resolutions, with agreement "on the scales on which all three resolutions are expected to be
  accurate"; contaminated objects left out by a stated rule (P15-25). (h) Errors sorted into kinds, each
  estimated "by varying each of these separately"; only the difference between realisations "causes a
  significant change"; the largest and smallest over all runs are drawn, and "The true value is expected to lie
  between these curves" (P15-28). (i) A trend given with its chance of arising from nothing (77 % from 43
  unrelated points) and read as "not to claim that such correlations do not exist" (P15-26). (j) Two tests "not
  completely independent", where "passing of the first test does not automatically guarantee passing of the
  second" (P15-27).
- In the kit: group 3's proof test and the counts of Q8 and Q10; and the comparison of the kit's versions that
  his words of 10 December name.
- Law carried: (d) carries as a rule of size: the misses caused by what a worker was not given are brought well
  under the fault share of a worker given everything (e0 of Q8) and no further, since below that the tokens buy
  nothing; and the mean of the misses understates the danger when their distribution has a tail (S7-4). (b): a
  check on the whole job (the suite passes) is the field's energy: one large fault at one place hardly moves it.
  (a): the reference is a worker with the whole context, on a sample of places. (f): two forms of the kit are
  compared on the same jobs and the same places.
- Condition carried: (f) is broken in part: a model's draw cannot be held fixed (the record's group 1: "a model's
  output differs from run to run"); the job, the places and the checks can be. (d) needs e0 measured. (e) is met
  wherever a check is satisfied by construction (a test the writer saw and fitted); the record's group 3, point
  3, says the same from another field.
- Size carried: the field's: under 1 % of the total at theta 0.9; the 99.99th percentile about ten times the rms
  where there are no tails (P16-30). In the kit: none before Q8.
- Group: new: measuring the result. It touches group 3.
- Competes with, depends on: (e) competes with S7-10's mutual pairs, which keep a law by construction (list d,
  7).
- Opened: account only.

### S7-18. Many workers writing into one record through a host that only serves
- From: `ACC-P15`: P15-31, P15-32, P15-33, P15-34.
- In the field (all [account]; Salmon's appendix F): where a host program controls the parallel machine, a change
  "often requires separate but coordinated changes to both the node program and the host program. The necessary
  coordination is a rich source of minor bugs". Turned round: the parallel program asks, and the host "does
  nothing more than read requests from the cube, act on them and return appropriate responses", "unchanged from
  one application to the next". **Rules:** a call made by all is made "with identical arguments"; data that
  differ go through calls of their own, delivered "in order of increasing processor number"; in the form without
  lock-step each node keeps its own offset into a file, so that "the order of the data in output files does not
  depend on tiny variations in processor speed"; in append mode nothing is lost and "each record in the file must
  usually be tagged to indicate its originator". **Limits:** about twenty files open at once; the host can be
  swamped "if every node were to simultaneously request the same resource". **Cost:** "increased code size in
  node programs", about 6 kbytes a node for one library routine: "it is not any slower to perform inherently
  sequential tasks simultaneously in many processors, [but] a copy of the code must reside in each processor".
- In the kit: the dispatcher and the record as a fixed service, and the workers' entries in it.
- Law carried: no law. The rules: what every worker says alike is said once; an entry is placed by the place it
  belongs to and not by when it arrived; an appended entry carries its origin.
- Condition carried: met in the shipped design (one program; workers propose). The cost carries: common
  instructions stand in every worker's prefix and are read at every request; this is the "code copies" term of
  S7-15's memory split.
- Size carried: the field's: 6 kbytes of 512 a node, about 1 %, for one routine [mine]. In the kit: (the common
  part of a prefix) x (requests) x r.
- Group: 8; also 5 (its point 1).
- Competes with, depends on: depends on S7-15 for the count of the copies.
- Opened: account only.
