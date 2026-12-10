# Account P15: the Barnes-Hut tree code, Salmon 1991 thesis, part 2 of 2 (reader P15, Opus, 2026-12-10)

In the field's own terms; no judgment, no design, nothing carried over. Field account read first:
`research-tree/build/units/kit-redo/FIELD-TREE-barnes-hut.md` (lines 1-85; it names `salmon1991-thesis` only as unread,
lines 8 and 82, and "Salmon and Warren's rule" in BT-A, line 15). Every entry below is new to it unless it says so.

Plain copy: `C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\tree\barnes-hut\salmon1991-thesis\text.txt`
(11,082 lines; part 2 = lines 5542-11082; first line read 5542, which falls inside section 7.1, the orthogonal recursive
bisection; reader P14 holds lines 1-5541). The plain copy is an OCR of a typescript: symbols are often garbled (theta as
"e", "()" or "0"; subscripts split onto their own lines). Quotations keep the plain copy's text; where a symbol is
garbled the reading is given in brackets.

| id | key | lines in plain copy | lines read | entries written |
|---|---|---|---|---|
| X-121 | salmon1991-thesis | 11,082 | 5542-11082 (part 2 of 2; 5,541 lines) | 34 (P15-1 to P15-34) |

## P15-1. Split each domain along its longest side, with inertia (X-121 salmon1991-thesis)
- What it is: in orthogonal recursive bisection (ORB) each processor must hold the data of a volume larger than its
  domain by an interaction length in every direction, so domains with high aspect ratio cost memory. Splitting along
  the largest of the three Cartesian extents gives the smallest total memory; the price is that "the correspondence of
  hypercube neighbors with physical neighbors is all but lost". Because the load balancer uses the last step's balance
  and works best when splitting directions stay the same, a small "inertia" is added.
- Law: memory is minimised at fixed volume V = LxLyLz by a cube; "Splitting along the largest of the three Cartesian
  directions leads to the smallest total memory requirement" (eqs. 7.9-7.10, lines 5542-5547; the equations' bodies are
  lost in the plain copy). Inertia rule: "the splitting coordinate changes only if the extent of the domain in its
  longest direction is more than 20% larger than the extent in the direction that was split on the last timestep"
  (lines 5567-5569).
- Sizes: 20 % threshold for changing the split coordinate (line 5568).
- Conditions: chosen because "a significant fraction of the computational overhead associated with the parallel
  implementation is proportional to the amount of memory required by each processor. This overhead is much greater than
  the overhead associated with data communication" (lines 5565-5566). Example of high-aspect domains: a two-galaxy
  system (Figs. 7.5, 7.7, lines 5551, 5560).
- Cannot do: loses the match between hypercube neighbours and physical neighbours (line 5564).
- Depends on: P15-2 (the interaction volume each domain must store); the ORB load balancing of the first half.
- Place: section 7.1 end, eqs. 7.9-7.10, Figs. 7.5-7.7; lines 5542-5569.

## P15-2. The locally essential tree: each processor keeps only the part of the tree its domain can need (X-121)
- What it is: after decomposition each processor has its bodies but not the data to compute their forces. Because a
  body in a limited domain reaches only a subset of the tree, each processor needs only the "locally essential" subset;
  "If it were not for this fact, the domain decomposition would be a waste of time, because every processor would need
  to construct the entire BH tree" (lines 5572-5575). Without it "Large simulations would be impossible on distributed
  memory parallel computers because there would not be enough local memory" (lines 5582-5583). The author notes such
  subsets are "common to many algorithms which may be parallelized loosely synchronously" (line 5579).
- Law: BuildTree (Code 7.4, lines 5592-5598): build the local tree; for each bisection made by the decomposition,
  (1) traverse and queue any data that may be needed on the other side of the bisector, (2) traverse again and delete
  data that can never be needed on this side, (3) exchange queued data with the partner processor across the bisector
  and merge it into the tree; then housekeeping. Invariant, proved by induction: after each iteration all data that may
  be needed anywhere in a processor's current subdomain is held by some processor of its current subset (lines
  5608-5613); after the last bisector the subset is the processor alone, so it holds exactly the locally essential set
  (lines 5614-5615).
- Sizes: example of a 16-processor system, data passing 0110 -> 1110 -> 1010 -> 1011 (Fig. 7.8, lines 5619-5623, 5730).
- Conditions: relies on ORB producing subsets that are subcubes of the hypercube and whose domains together form a
  rectangle (lines 5604-5608). The pattern is like Furmanski's "Crystal Accumulator", an iteration over hypercube
  channels with operations that modify the data between steps (lines 5615-5618).
- Cannot do: none stated.
- Depends on: P15-3 (the domain opening test), P15-4 to P15-7 (queueing, multipoles, pruning, insertion).
- Place: section 7.2, Codes 7.3-7.4, Fig. 7.8; lines 5570-5623.

## P15-3. The domain opening test: may any point of a domain need to open this cell? (X-121)
- What it is: DomainOpeningCriterion(Domain, Cell) returns true if there exists a test point in the domain for which the
  ordinary opening criterion would open the cell (Code 7.3, lines 5584-5585). It decides what is sent and what is
  pruned. It must answer before the cell's final contents are known; only the cell's geometry and the domain's are
  available (lines 5991-6000).
- Law: errors may be one-sided only: "the correctness of the algorithm is assured if the DomainOpeningCriterion returns
  'false-positives,' but no 'false-negatives'" (lines 5993-5994). A false positive costs "unnecessary data
  communication, and memory usage" (lines 5994-5995); a false negative leaves a processor that tries to inspect
  descendants "which would not be available" (lines 5996-5998). For the original BH rule, since the centre of mass can
  lie anywhere in the cell, the test is Code 7.22: open if "Distance from nearest point In Cell to nearest point in
  Domain < size of cell" [divided by theta] (lines 6008-6012; the theta is garbled as "ex").
- Sizes: none stated.
- Conditions: with the BH opening rule this test gives "a very large number of false-positives" because the domain-to-
  cell-edge distance can be much less than the true distance to the centre of mass (lines 6013-6016, Fig. 7.11). With
  the edge-based opening rules of chapter 6 the same test applies, but there are no false positives: "the distance used
  by DomainOpeningCriterion is precisely the same as the distance used by the OpeningCriterion itself" (lines
  6059-6061). Second, a given accuracy is reached with a much larger theta under edge rules (Figs. 6.6, 6.7); the tree
  building, storing and multipole overhead "depends only on the value of [theta], but is independent of which
  OpeningCriterion is used", so with edge rules "the tree building overhead is much smaller" in memory and cpu (lines
  6061-6067).
- Cannot do: it cannot use the cell's final centre of mass (line 6005).
- Depends on: the opening criteria of chapter 6 (first half).
- Place: Code 7.3; section 7.3, Code 7.22, Figs. 7.10-7.11; lines 5584-5589, 5989-6067.

## P15-4. Select for sending: walk down until the far side can never look inside (X-121)
- What it is: TraverseAndQueue starts at the root and enqueues a cell if it is a leaf cell or a multipole terminal
  cell, or if it fails the domain opening test for the other side's domain; otherwise it recurses into the children
  (Code 7.5, lines 5750-5752). Enqueued nodes satisfy two properties: their parent passes the domain test for the other
  domain (it may be needed there), and the node is terminal or fails the test (the other side can never "look inside")
  (lines 5754-5763). On enqueueing, multipoles of internal cells are computed at once, because the tree will be pruned
  and receive inserts before the cell is actually sent (Code 7.6, lines 5758-5767).
- Law: Codes 7.5 and 7.6 as above; the cell is marked TransmissionPending and a pointer recorded in a list scanned
  during communication (line 5759).
- Sizes: none stated.
- Conditions: ComputeMpoles "must be called early enough that we can be sure that the tree has not been disturbed by
  'pruning' or insertion" (lines 5766-5767).
- Cannot do: none stated.
- Depends on: P15-3, P15-5, P15-8 (cell types and flags).
- Place: section 7.2.2.1; Codes 7.5-7.6; lines 5748-5767.

## P15-5. Multipoles computed only when needed, marked by a correctness bit (X-121)
- What it is: in parallel, multipoles are computed only when needed; a MultipolesCorrect bit says whether a cell's
  stored moments are up to date with its descendants. The parallel axis theorem must not be used to translate a cell's
  moments unless they are correct. Leaves can now hold multipole terminal cells (TCells) as well as bodies; for a cell
  with TCell descendants, direct summation never pays, since each TCell needs a ParAxis call "equal in expense to the
  one call to ParAxis that would translate the entire cell" (lines 5769-5778).
- Law: ComputeMpoles (Code 7.7, line 5780): if correct, return; else zero, translate each child into the cell, set the
  bit. TranslateMpoles (Code 7.8, lines 5791-5795): leaf cell -> BodyMpole for each body; TCell -> ParAxis; a child with
  correct moments and (ContainsTCells or Nbody > Ncutoff) -> ParAxis; else recurse to grandchildren (the comparison sign
  is garbled at line 5792; reading from the sequential optimisation of section 4.2).
- Sizes: Ncutoff named, value not given here (line 5792).
- Conditions: the section 4.2 optimisation (conditional direct summation) "is never applied to cells that contain a
  TCell" (lines 5776-5777). Inserting into a cell clears its bit (Code 7.16, line 5898).
- Cannot do: none stated.
- Depends on: P15-8 (flags Nbody, ContainsTCells, set in the insertion functions, line 5777).
- Place: section 7.2.2.2, Codes 7.7-7.8; lines 5768-5795.

## P15-6. Prune what this side can never need, replacing it by a multipole terminal cell (X-121)
- What it is: unneeded cells fail the domain test for the processor's own subset's domain and are not terminal
  (lines 5786-5796). TraverseAndPrune applies PruneDescendants to them: compute the moment first ("this is the last
  opportunity to compute a correct multipole expansion for that data"), free the subtree, and replace the internal cell
  by a TCell (lines 5796-5800, Codes 7.9-7.11). The pass "conserves a processor's memory by reclaiming data which was
  transitted through a processor, but which is not needed by the processor itself, or any other member of its current
  subset" (lines 5619-5620).
- Law: Codes 7.9-7.11, lines 5804-5820. Deletion of an object pending transmission is deferred: ZapCell sets FreeWhenSent
  if TransmissionPending is set, else frees at once (Code 7.12, lines 5806-5809, 5828-5830). An object with FreeWhenSent
  "has been completely disconnected from the tree ... we may safely delete it immediately upon its transmission, without
  fear of leaving a 'dangling pointer'" (lines 5807-5809).
- Sizes: none stated.
- Conditions: no garbage collector is assumed; memory of any disconnected object must be returned explicitly (lines
  5736-5738).
- Cannot do: none stated.
- Depends on: P15-3, P15-5, P15-8.
- Place: section 7.2.2.3, Codes 7.9-7.12; lines 5786-5809.

## P15-7. The communication needs: fixed-size blocks, a filter after each send, per-item receive (X-121)
- What it is: the algorithm needs only to queue many fixed-size blocks, run a function SendFilter after each block is
  on its way (clear TransmissionPending; free if FreeWhenSent), and process blocks one at a time on receipt (lines
  5811-5822, Code 7.13). Overlap of sending and receiving is not required but can be used. Communication can be a few
  large transfers (one per channel) or many small ones. Only the multipole expansion and its centre are sent for a cell,
  not the children or tree structure; for a leaf cell, positions and masses of bodies, not velocities (lines 5834-5841).
  The outgoing stream has two kinds: multipole cells and foreign bodies; they may be sent in two phases or mixed with
  "a very small amount of control information" (lines 5841-5844).
- Law: none stated beyond Codes 7.12-7.13. Memory-tight variant: send FreeWhenSent objects first, and buffer or overlap
  so freed space takes the incoming data (lines 5846-5849). "The algorithm performs correctly in any case" (line 5851);
  received data may be inserted before all enqueued objects have been sent (lines 5849-5851).
- Sizes: on the NCube, incoming and outgoing arrays "of order a few hundred objects", buffers "of about ten thousand
  bytes, or a few hundred data objects" (lines 5858-5863); only pointers were copied during queueing (line 5859).
- Conditions: buffer size set by two pulls: large enough that latency does not hurt speed, small enough to use "a
  negligible fraction of the available memory" (lines 5862-5863). Works on any system with blocking point-to-point
  communication (CrOS III, ExPress, Cosmic Kernel, Vertex; line 5824). An interrupt-driven receive model needs critical
  sections where FreeWhenSent is set (Codes 7.12, 7.20; lines 5855-5856).
- Cannot do: "any particular set of assumptions is likely to be violated by some system" (line 5811).
- Depends on: P15-4, P15-6, P15-8.
- Place: section 7.2.2.4, Code 7.13; lines 5810-5863.

## P15-8. Cell and body types, and the flags that keep sending and merging consistent (X-121)
- What it is: four object types: local body (LBody, full physical data, inside the domain), foreign body (FBody,
  position and mass only), leaf cell (LCell, a list of bodies, no multipoles, since a direct sum is always used there),
  internal cell (ICell, multipoles and up to eight daughters), and multipole terminal cell (TCell, outside the domain,
  "guaranteed that no force evaluation in the processor's domain could ever require 'looking inside'") (lines
  5626-5634, 5733-5734). Flags per cell: MpolesCorrect, TransmissionPending, FreeWhenSent, Nbody, ContainsTCells (lines
  5739-5747).
- Law: none stated beyond the definitions.
- Sizes: up to eight daughter cells (line 5631).
- Conditions: TCells "always have a correct multipole, and LCells have no multipole moments at all" (lines 5740-5741).
- Cannot do: none stated.
- Depends on: none.
- Place: section 7.2.1; lines 5624-5747.

## P15-9. Merging received data without corrupting what is still to be sent (X-121)
- What it is: received bodies and TCells are inserted like the sequential Insert (Code 2.1), with three
  complications: cells pending transmission, TCells in stream and tree, and incoming TCells whose level the local tree
  has not yet reached (lines 5864-5883). If an insert would modify a TCell or LCell that is pending transmission, an
  exact copy is put into the tree and the original is severed and marked FreeWhenSent, so "items which have been
  queued for transmission are sent in their original form"; otherwise an incoming body could be merged into an
  outgoing TCell and "we would effectively be returning the Body back to the processor from which it came, hidden
  inside the TCell" (lines 5871-5875). A TCell met during an insert simply absorbs the new object into its multipole
  (BodyMpole or ParAxis), since TCells are "unopenable by any processor in the current (or subsequent) processor
  subset" (lines 5876-5879). A received TCell must sit at exactly the same size and place as in its origin; FindParent
  refines the local tree, creating intermediate cells, until a parent exactly twice its size exists (lines 5880-5886,
  Code 7.21, Fig. 7.9).
- Law: Codes 7.14-7.21, lines 5887-5986. A leaf cell takes a body directly if it holds fewer than m bodies, else it is
  replaced by an internal cell (Code 7.18, lines 5917-5924). An incoming TCell landing on an existing TCell is added by
  ParAxis; on an existing leaf cell, the leaf's bodies are added to the cell's multipole and the leaf removed (Code
  7.19, lines 5926-5932).
- Sizes: m bodies per leaf cell (symbol only, line 5921).
- Conditions: TCell centres are "implicitly located at the center of their cubical volume" (lines 5881-5882).
- Cannot do: none stated.
- Depends on: P15-5, P15-6, P15-8.
- Place: section 7.2.2.4 (insertion), Codes 7.14-7.21, Fig. 7.9; lines 5864-5986.

## P15-10. Overhead as a sum of parts: imbalance, complexity, communication, waiting (X-121)
- What it is: a set of measures for any loosely synchronous parallel program built on a basic unit of calculation (one
  time step here; "a matrix inversion, a single cycle of relaxation, an FFT" elsewhere, lines 6099-6103). Per-processor
  times are measured and reduced by statistics max, avg and slow (the value on the processor with the largest t_step).
  The efficiency "lacks simple algebraic properties"; the overhead f = 1/E - 1 is a sum of parts each tied to one aspect
  of the implementation, so that one "can predict how it will perform in a situation with, for example, more or faster
  processors, faster communication or a larger data set" (lines 6216-6268).
- Law: T_step = max(t_step) (8.1); t_step = t_work + t_comm + t_wait (8.2); T_step = T_imbal + T_work + T_comm + T_wait
  (8.3) with T_imbal = slow(t_work + t_comm) - avg(t_work + t_comm), T_work = avg(t_work), T_comm = avg(t_comm), T_wait =
  slow(t_wait) (8.4); T_imbal = T_iwork + T_icomm (8.5-8.6); T_work = T_cplx + T_intrinsic (8.7); T_intrinsic =
  T_oneproc / N_proc (8.8); S = T_oneproc / T_step (8.9); E = S / N_proc = T_intrinsic / T_step (8.10); f = 1/E - 1 =
  (T_step - T_intrinsic) / T_intrinsic (8.11); f = f_imbal + f_cplx + f_comm + f_wait, each part = T_x / T_intrinsic
  (8.12-8.16). Lines 6107-6263.
- Sizes: the cost of computing the statistics is "negligible, measured in msec, at most" (line 6164).
- Conditions: waiting is taken with the slow statistic, with no separate "waiting load imbalance": "Synchronization
  delays represent a form of 'microscopic' load imbalance anyway" (lines 6156-6158). T_oneproc cannot be measured for
  large runs (no virtual memory; a thrashing run would not reflect it) and must be extrapolated from small runs (lines
  6189-6192).
- Cannot do: "it almost impossible to produce an entirely satisfactory analysis of parallel performance" given the many
  measures and parameters (lines 6071-6073).
- Depends on: a defined basic unit t_step (line 6099).
- Place: sections 8, 8.1, 8.1.1; eqs. 8.1-8.16; lines 6070-6268.

## P15-11. Memory overhead as a sum of parts: code copies, copied data, imbalance (X-121)
- What it is: for O(N log N) or better algorithms memory, not cpu cycles, can be "the limiting resource" (lines
  6270-6274). Code is replicated on every processor, a "hidden cost of using very many processors" (lines 6275-6276).
  Memory overheads are defined in the same additive way as time overheads.
- Law: m_step = d_step + C (8.17); M_step = max(m_step) (8.18); M_oneproc = D_oneproc + C_oneproc (8.19); M_intrinsic =
  M_oneproc / N_proc (8.20); M_ohead = M_step - M_intrinsic (8.21) = M_code + M_copy + M_imbal (8.22), with M_code = C -
  C_oneproc / N_proc, M_copy = avg(d_step) - D_intrinsic, M_imbal = max(d_step) - avg(d_step) (8.23); dimensionless g_code,
  g_copy, g_imbal = each over D_intrinsic (8.24). Lines 6285-6359.
- Sizes: none stated.
- Conditions: assumes equal memory per processor that "cannot be shared or repartitioned dynamically" (line 6301).
  D_intrinsic is the unit "Because of its extremely simple dependence on N in the BH algorithm" (lines 6348-6349).
- Cannot do: none stated.
- Depends on: P15-10 (the same construction).
- Place: section 8.1.2; eqs. 8.17-8.24; lines 6269-6361.

## P15-12. A part of the work that does not change with the processor count, used to estimate the one-processor time (X-121)
- What it is: T_oneproc cannot be run for large N (single-processor runs reach only about 2,000 bodies, too few to tell
  N log N from small powers of N; lines 6402-6403, 6474). A subset of the step that (1) is independent of the number of
  processors and (2) estimates T_oneproc is used instead: force evaluation after the tree is built. Each body's force is
  computed on exactly one processor, with "exactly identical" interactions to the sequential code, and "absolutely no
  synchronization or communication" in that phase (lines 6475-6480). Nproc x t_force curves for 1 to 512 processors
  "lie almost exactly on top of one another" (Fig. 8.2, lines 6480-6482).
- Law: T_oneproc = T_force|Nproc=1 + eN (8.26); T_oneproc = sum over processors of t_force + eN (8.28); T_intrinsic =
  avg(t_force) + e N_grain (8.29); N_grain = N / N_proc (8.30). Lines 6517-6551.
- Sizes: e = 0.0060 s (Jaffe sphere), 0.0059 s (uniform sphere), 0.0063 s (merger) (8.27, lines 6524-6528).
- Conditions: holds "to within the accuracy of our time measurements" (line 6517). Force time per fixed N falls slightly
  with more processors: many interactions are with multipole terminal cells, which need no opening test, where one
  processor meets internal cells whose test returned false; "small but noticeable" (lines 6483-6486). Warren's version
  replaces explicit traversal by hash-table lookup and drops all opening-test calls; Barnes uses a similar mechanism to
  vectorise the walk (lines 6487, 6515-6516).
- Cannot do: the author expects that the Warren/Barnes change gives a small overall gain here, "but the approach may have
  other advantages" (line 6516).
- Depends on: P15-10.
- Place: section 8.2.2, eqs. 8.26-8.30, Fig. 8.2; lines 6400-6551.

## P15-13. Speedup and overhead depend on grain size; the benchmark set (X-121)
- What it is: speedup is about linear in processors and then flattens; the flattening point grows with problem size,
  "larger problems admitting of greater parallelism" (lines 6555-6559). Overhead is "a fairly rapidly decreasing function
  of grain-size, and a fairly slowly growing function of N proc" (lines 6562-6563). In the regime of many bodies and
  many processors almost all overhead is f_wait and f_cplx; f_comm and f_imbal are negligible; all parts follow the same
  trend (lines 6565-6610).
- Law: overhead often depends on N and N_proc only through N_grain [6], "things are not so simple for us" (lines
  6559-6561).
- Sizes: largest runs on 512 processors: overhead "below 35%", speedup "in excess of 380" (lines 6563-6564). Benchmarks:
  three model types (uniform sphere; Jaffe sphere cut at A = 10, the "worst case" for load balance; particles drawn from
  a 180,000-body merger run) (lines 6369-6386); NCube/10, 512 kbytes per processor (line 6387); edge-distance opening
  criterion, Cartesian metric, theta_edge,Cart = 1.4 (lines 6387-6388); 7 to 10 steps per run, first two excluded as
  transients (lines 6391-6393); N from 100 to 200,000, processors 1 to 512 (Fig. 8.3, lines 6579-6587). Testing on 8 or
  64 processors "often failed to illustrate the difficulties" of several hundred (lines 6075-6076).
- Conditions: "considerable evidence" that larger grain sizes (more memory per processor) lower every overhead (lines
  6609-6610).
- Cannot do: Tstep in Fig. 8.1 shows "diminishing returns" for many data sets at 512 (lines 6397-6398).
- Depends on: P15-10, P15-12.
- Place: sections 8.2, 8.2.1, 8.2.3, Figs. 8.1, 8.3, 8.4; lines 6363-6399, 6554-6650.

## P15-14. One-processor memory per body and per cell (X-121)
- What it is: the single-processor data requirement, from words per object and the expected count of cells.
- Law: D_oneproc = 17.5 N words; D_intrinsic = 17.5 N_grain words (8.31, lines 6657-6658); the cell count is eq. 8.32
  (body lost in the plain copy, from chapter 2; line 6665).
- Sizes: body 8 words (1 mass, 3 position, 3 velocity, 1 type); cell 19 words (1 mass, 3 centre, 6 quadrupole, 8 child
  pointers, 1 type and flags) (lines 6662-6665). Confirmed by single-processor runs limited to N < 5000 by memory (lines
  6669-6670).
- Conditions: "a very good theoretical as well as empirical basis" (line 6655).
- Cannot do: none stated.
- Depends on: the cell-count bound of chapter 2 and appendix A (P15-20).
- Place: section 8.2.4; eqs. 8.31-8.32; lines 6653-6670.

## P15-15. Natural grain size: memory per processor grows faster than linearly in what it can hold until the grain reaches the interaction count (X-121)
- What it is: copied and imbalanced memory overheads fall quickly with N_grain (Figs. 8.5, 8.6); "if processor memory is
  doubled, we are capable of running a simulation with more than twice as many particles" (lines 6823-6832, Fig. 8.7).
  Reason: grain sizes on the NCube are small against the algorithm's "natural" grain size, the number of interactions
  per body N_int, about proportional to log N "with a constant of proportionality roughly of order 100" (lines
  6846-6848). Crude model: the N_int interactions are with the nearest bodies in a ball of radius R_int; the processor's
  domain is a sphere of radius R_grain (lines 6849-6851; "This assumption is grossly inaccurate", line 6854).
- Law: M = m_a N_grain (1 + (N_int / N_grain)^(1/3))^3 (8.34); d log N_grain / d log M = 1 + (N_int / N_grain)^(1/3)
  (8.35) (lines 6887-6906). For N_grain much above N_int, N_grain is proportional to M; for smaller grain sizes the slope
  can be well above 1; "the 'natural' grain size for the algorithm is simply the value of N int" (lines 6908-6909).
  Empirical fit: M_copy / N_grain = f(q), q = N_grain / (N_int log2(N_proc)) (8.36 by the axis label of Fig. 8.9, line
  6976); a line of log slope -2/3 fits: M_copy = N_grain f(q), alpha about 2/3 (8.37, lines 6926-6930). With N_int
  proportional to log N = log N_grain + log N_proc (8.38): for N to infinity at fixed N_proc, M_copy proportional to
  N_grain^(1-alpha) (1 + log N_grain / log N_proc)^alpha (8.39); for N_proc to infinity at fixed N_grain, M proportional
  to log^alpha(N_proc) (1 + log N_proc / log N_grain)^alpha (8.40) (lines 6932-6994).
- Sizes: alpha about 2/3 (line 6930); conclusions: for fixed N_proc and large N_grain, M_copy grows as a power of N_grain
  "near to 1/3"; for fixed N_grain and large N_proc, as a power of log N_proc "near to 4/3" (lines 6998-6999). In the
  largest runs N_grain and N_int are "roughly comparable" (line 6910).
- Conditions: the data lie in the transition from small to large N_grain and from O(N^2) to O(N log N) behaviour, so "no
  simple, well motivated model for the memory usage seems to fit the data" (lines 6914-6920); eq. 8.35 "is a very poor
  model"; its "sole utility is to motivate the existence of a natural grain-size" (lines 6912-6913).
- Cannot do: extrapolation "must be regarded as conjecture"; "The specific value of [alpha] in Eqn. 8.37 is highly
  suspect" (lines 6926-6927, 6996).
- Depends on: P15-11, P15-14.
- Place: sections 8.2.5-8.2.6; eqs. 8.33-8.40; Figs. 8.5-8.9; lines 6671-6999.

## P15-16. The cost of parallel complexity is the cost of the extra copied data (X-121)
- What it is: force evaluation in parallel has no complexity overhead (slightly negative, P15-12). Little of it comes
  from ORB (median searches) or from the extra comparisons and bit-setting of insertion. "Almost all of the additional
  complexity is due to the fact that the number of Cells and Bodies in a locally essential tree is considerably larger
  than the [1/N_proc] times the number of Cells and Bodies in the equivalent complete sequential tree", so InsertBody,
  BodyMpole and ParAxis run more often; the tree descent is cheap, "the computation of new multipole moments for each
  inserted item constitutes the vast majority of T cplx" (lines 7003-7055).
- Law: T_cplx = c M_copy, c about 0.2 (sec/kbyte) (8.41, lines 7059-7061). f_cplx = T_cplx / T_intrinsic proportional to
  f(q) / N_int (8.43, lines 7077-7078). Limits: N_proc to infinity at fixed N_grain: f_cplx proportional to log(N_proc)
  (8.44, line 7087); N_grain to infinity at fixed N_proc: f_cplx proportional to (log N_grain)^(1/3) / N_grain^(2/3)
  (8.45, lines 7094-7110; reading of the garbled form from the -2/3 statement at line 7113).
- Sizes: c about 0.2 sec/kbyte (line 7061); Fig. 8.12 curves have log slope about -2/3 for small q (lines 7082-7083).
- Conditions: the three model types "all coincide" in Fig. 8.11, so c "depends, of course, on the particulars of the
  implementation, but does not depend on the detailed distribution of bodies in space" (lines 7065-7070). "adding more
  processors of a fixed size will lead to a degradation of performance which grows very slowly (logarithmically)";
  overhead "decreases rapidly (as the -2/3 power)" with grain size, "and hence, processor memory" (lines 7112-7113).
- Cannot do: none stated beyond the conjectural status of 8.37 (P15-15).
- Depends on: P15-2, P15-9, P15-15.
- Place: section 8.2.7; eqs. 8.41-8.45; Figs. 8.10-8.12; lines 7000-7195.

## P15-17. Waiting overhead: synchronisation at each of log2(N_proc) exchanges (X-121)
- What it is: with synchronous communication, waiting can happen only where data is exchanged, and every such point is
  explicit in the program (lines 7202-7203). Two places: ORB (an exchange with each of log2(N_proc) processors; each
  median search is a root-finding whose every function evaluation synchronises the processor subset; but the time
  between synchronisations is short and about equal, so the wait is small and the whole of ORB is "negligible compared
  to Tintrinsic", lines 7204-7209), and tree building, where most waiting occurs: log2(N_proc) iterations, each with two
  traversals, an exchange with an implied synchronisation, and insertion (lines 7210-7255). The wait at each point
  depends on the work since the last point on the processor and on its partner (lines 7255-7256). f_wait is "the
  largest identifiable fraction of the total overhead in large simulations" (lines 7199-7200).
- Law: pessimistically, f_wait proportional to f_cplx log2(N_proc) (8.46); f_wait proportional to (log2(N_proc) / N_int)
  f(q) (8.47); the data lie on log slope -1 in q, so if that holds, f_wait proportional to log2(N_proc) / (q N_int) =
  (log2(N_proc))^2 / N_grain (8.48). Lines 7259-7288. Growth: "as the square of the logarithm of N proc" at fixed
  N_grain; falling "as the inverse of Ngrain" at fixed N_proc (lines 7290-7294).
- Sizes: Fig. 8.13 f_wait range about 0.0007 to 0.1 over grain sizes 4 to 1000 (axis labels, lines 7218-7240).
- Conditions: the fit of Fig. 8.14 is "not as convincing as" Fig. 8.12, "accurate to within a small numerical factor for
  the data available" (lines 7277-7278); 8.48 holds only "If that trend continues to hold for data outside the regime we
  have studied" (lines 7278-7279).
- Cannot do: none stated.
- Depends on: P15-2, P15-16.
- Place: section 8.2.8; eqs. 8.46-8.48; Figs. 8.13-8.14; lines 7198-7354.

## P15-18. Communication overhead follows the copied data, sent in few large blocks (X-121)
- What it is: data for sending is queued and sent in large blocks (largest size set by memory), so there are few large
  messages, throughput matters more than latency, and T_comm is about proportional to the data sent; since the copied
  data behind T_cplx must have been sent, T_comm is roughly proportional to T_cplx (lines 7368-7375). All communication is
  between processors with the logical structure of a hypercube; "the logical hypercube structure is the natural one of
  the algorithm"; on other hardware it must be mapped and routed (lines 7375-7381).
- Law: f_comm = T_comm / T_intrinsic; communication is often described by the ratio of a characteristic communication
  time to a characteristic calculation time, but "real computers are rarely so simple" (latency, throughput, load
  dependence; integer, floating-point, vector) (lines 7358-7363).
- Sizes: on the NCube communication overhead is "about a factor of 10 smaller than other overheads", so it "will not be a
  significant problem on any machine with a suitably defined ratio of Tcomm and Tcalc less than ten times the ratio for
  the Ncube" (lines 7364-7365). Fig. 8.15 range about 0.001 to 0.1 (lines 7385-7397).
- Conditions: a larger ratio only makes f_comm the dominant overhead, not necessarily large; f_comm falls quickly with
  grain size, "so a poor communication system may still be compensated for by a large grain size, i.e., memory" (lines
  7365-7367).
- Cannot do: "it is difficult to predict with precision how an algorithm will perform on another type of hardware"
  (lines 7363-7364).
- Depends on: P15-7, P15-16.
- Place: section 8.2.9; Fig. 8.15; lines 7357-7409.

## P15-19. Load imbalance: the floor set by discrete bodies (X-121)
- What it is: with grain size above 100 the imbalance is well below the other overheads; the communication part of the
  imbalance is at least ten times smaller than the communication overhead and about as likely positive as negative; the
  imbalance is almost all computation (lines 7413-7417). The balancer (dynamically adjusted target percentile in ORB,
  section 7.2 [7.1]) keeps the computational imbalance "within a factor of a few times [N_grain^-1/2]" (lines
  7418-7419).
- Law: balance can only be reached by moving whole bodies, about N_grain per processor; the "roundoff error" of this is
  of order N_grain^(-1/2), so under good conditions the residual imbalance is proportional to N_grain^(-1/2) (lines
  7419-7421; exponent garbled as "N;;'~in", reading from context).
- Sizes: N_grain > 100 threshold (line 7414); factor of ten (line 7415); Fig. 8.16 lower axis 0.01 (line 7452).
- Conditions: "when the balancing algorithm is working effectively" (line 7421).
- Cannot do: "This level of load imbalance is generally the best that one can hope for" (lines 7419-7420).
- Depends on: the ORB balancer of section 7.1 (first half).
- Place: section 8.2.10; Fig. 8.16; lines 7412-7462.

## P15-20. Summary of the parallel overheads: where the remaining cost sits (X-121)
- What it is: "The most significant remaining sources of overhead are processor synchronization and additional parallel
  complexity"; imbalance very low; communication "completely negligible" (lines 7466-7468). Further reduction seems
  unlikely "without drastically modifying the algorithm"; Warren's approach may remove some complexity overhead "by
  eliminating redundant calculation and storage of multipole moments", while communication rises (lines 7468-7470).
- Law: none stated.
- Sizes: removing all overhead would make the program "only run about 35% faster (less for larger problems)" (lines
  7470-7471).
- Conditions: on the NCube data of section 8.2.
- Cannot do: "the algorithm of Chapter 7 has probably reached the point of diminishing returns" (lines 7471-7472).
- Depends on: P15-13 to P15-19.
- Place: section 8.3; lines 7465-7472.

## P15-21. The expected number of cells grows no faster than linearly in N; the depth no faster than log N (X-121)
- What it is: appendix A proves that the average number of cells C_avg in a BH tree of N bodies (leaf capacity m) is
  bounded by C_m N, and outlines that the average depth D_avg is bounded by log8(d_m N). The method: write the counts
  through the cumulative binomial D_N,m(p) (probability a cell of volume fraction p holds more than m bodies), bound
  D_8N,m(p/8) against D_N,m(p) (lemmas 1 and 2), and use a growth lemma (lemma 3) on c(N) = C_avg/N between N and 8N,
  anchored on the computed curve of Fig. 2.7 (2.10 for depth) over a finite range.
- Law: Theorem C_avg(N) < N C_m for all N > 0 (A.1, line 7482). Lemma 1: D_8N,m(p/8) / D_N,m(p) < exp(N p^2 / (1 - p) +
  m(m+1) / (2(N - m))) (A.2, A.26; lines 7491-7495, 7737-7749). Lemma 2: if N p(1 - p) > 2m then D_8N,m(p/8) < D_N,m(p)
  (line 7499). Lemma 3: if f(Ax) < f(x) exp(d1/x^a1) + d2/x^a2 for x > x0 and f(x) < a0 on x0 < x < 8x0, then f is
  bounded for all x > x0 (A.3-A.6; lines 7501-7538, the bound's form garbled). The theorem: c(8N) < 8... + exp(m(6m+1)/
  (2N)) c(N) (A.67), matching lemma 3 with a1 = a2 = 1, A = 8, d1 = m(6m+2) [as printed], d2 = 1/8 (A.68-A.71, lines
  8113-8128); "The constants, Cm, in Table 2.1 are obtained simply by evaluating the right-hand side of Eqn. A.5" (line
  8131). Depth: d(N) = 8^(D_avg(N)) m / N [reading of the garbled A.72, line 8144] is bounded by a constant (A.72-A.84).
- Sizes: the anchors: x0 > 4000 for the cell bound (Fig. 2.7, line 7997); the depth bound read from Fig. 2.10 for 4000 <
  N < 32000, extended to all N1 > 4000 since any N1 = 8^k N with N in that range (lines 8200-8216). Split depth d0 with N >
  32m (line 8047).
- Conditions: the depth proof is "slightly less rigorous ... outlined, but not presented in as much detail" (lines
  8136-8141). Both proofs rest on the numerically computed curves of chapter 2 over a finite range of N.
- Cannot do: none stated beyond the depth proof being an outline.
- Depends on: the cell-count and depth model of chapter 2 (first half).
- Place: appendix A, A.1-A.2; eqs. A.1-A.84; lines 7474-8216.

## P15-22. The parallel tree code in four steps, applied to a 180,000-body merger (X-121, appendix B, Salmon, Quinn and Warren 1989)
- What it is: a reprinted conference paper. "The basic problem in designing a parallel algorithm is the decision of 'who
  gets what data, when?'" Given a decomposition, "each processor behaves as though it is performing the original
  sequential algorithm on a subset of the complete data set" (lines 8238-8240). Copying one merged tree to every
  processor limits a run to a tree that fits in 512 kbytes: good "when the total number of bodies is less than a few
  thousand, but it doesn't work at all for large numbers of bodies" (lines 8242-8245). Since each processor needs the
  detailed levels only in its own region, the algorithm is: "(a) Determine processor boundaries by recursive bisection
  of the estimated work. (b) Build the tree for the local particles. (c) Communicate to obtain only those details of
  other processors' trees which may be necessary for force computations. (d) For each local particle descend the tree
  and compute the force" (lines 8249-8251).
- Law: none stated.
- Sizes: 512-node NCUBE, 512 kbytes per node, 256 MB in all, "more than ten times the typical maximum process size on the
  X-MP" (lines 8236-8237); N log N methods allowed 10,000-100,000 particles in "a few tens of hours" on a CRAY 1 (lines
  8233-8235); force on 180,000 bodies in about 200 s, all overheads counted (theta = 0.8, monopole) (lines 8253-8254);
  speedup about 300 on 512 processors, from extrapolation of smaller runs (line 8274); Fig. 1 N = 1,000 to 50,000 (line
  8266).
- Conditions: "for a fixed problem size, the speedup begins to level off"; "if the problem size is allowed to grow with
  the number of processors, the speedup continues to increase"; "large parallel computers are generally well matched to
  large problems, but are a poor match to small problems" (lines 8275-8278).
- Cannot do: the one-processor time for 180,000 bodies could not be measured (lines 8255, 8274).
- Depends on: P15-2.
- Place: appendix B; lines 8219-8278. The paper's astrophysical results (shells around an elliptical after a merger with
  a companion of one tenth its mass; lines 8279-8332) hold no mechanism of how work is organised.

Appendices C (Quinn, Salmon and Zurek 1986, Nature 322; lines 8335-9027) and D (Zurek, Quinn and Salmon 1988, ApJ 330;
lines 9029-10209) are reprinted astrophysics papers: halo density profiles against the initial power spectrum, and halo
spin against the density of the environment. Their physical results are not written here. What they hold on how the
simulations were organised and made accurate follows (P15-23 to P15-27).

## P15-23. The same random numbers for every model, so that small systematic changes show (X-121, appendices C and D)
- What it is: the Gaussian initial field is realised from a pair of random numbers per mode (amplitude and phase); the
  same set of pairs is used for every power spectrum and every density parameter, so "the same" fragment of the universe
  is modelled under each, and "systematic changes which would otherwise be overwhelmed by the random nature of the
  initial perturbations" show (lines 8427-8437). "Therefore the 'same' halo is usually formed in universes with
  different values of [Omega]. This facilitates a discussion of small trends" (lines 9174-9179). Haloes that "maintain
  their identity" across runs are compared one to one (Figs. 4-6; lines 9375-9378, 9566-9568, 9765).
- Law: |delta_k| = sqrt(P(k)) R1, phi_k = 2 pi R2, R1 Gaussian, R2 uniform on (0, 1] (eqs. 7a-7b, lines 8411-8425; the
  amplitude form is garbled, reading from context).
- Sizes: none beyond the runs' (P15-25).
- Conditions: holds where the field can be written as a sum of modes: amplitude much smaller than the mean density
  (eq. 8, lines 8439-8447); beyond the linear regime mode coupling "invalidates the assumption of gaussian density
  perturbations" (lines 8449-8455). Normalisation chosen so that mass fluctuations on the scale of interest are 0.06
  (eq. 9, line 8463; 0.1 at 10 % of the box edge in appendix D, lines 9127-9128).
- Cannot do: in appendix E the variation between realisations of the same spectrum is the one modelling uncertainty that
  "causes a significant change in the signal" (lines 10259-10264; see P15-28).
- Depends on: none.
- Place: appendix C "Computer simulations", eqs. 6-9; appendix D sections II-IV; lines 8402-8467, 9174-9179, 9375-9378,
  9566-9568.

## P15-24. Hand-over between two codes at the point where the first stops being valid (X-121, appendices C and D)
- What it is: early evolution is run with a Fourier (cloud-in-cell) code on a 64^3 mesh, which allows "sufficiently many
  particles at very early times to imprint initial conditions without the danger of introducing errors via shot noise or
  aliasing"; it is "inaccurate on scales smaller than a few mesh spacings", so it is used only to set up the N-body runs,
  whose initial conditions are its output at z = 5.25 and/or 10.1 (lines 8476-8481; z about 10 or 5 in appendix D,
  lines 9132-9134). Not later: by then inequality (8) fails and eq. (6) "cannot be trusted" (lines 8479-8480).
- Law: none stated beyond the validity inequality (8).
- Sizes: 64^3 particles at z = 24, conventional mass 1.02 x 10^9 [garbled] solar masses, a (10 Mpc)^3 section (lines
  8474-8475); Zel'dovich growing mode only (line 8476, 9132).
- Conditions: the growing-mode-only start changes the turnaround law; the authors correct for it (eqs. 7a-9a, lines
  9674-9707).
- Cannot do: the Fourier code gives only "'blurred' but, nevertheless, informative pictures" at z = 0 (line 8481).
- Depends on: P15-23.
- Place: appendix C "Computer simulations"; appendix D section II; lines 8474-8481, 9132-9135.

## P15-25. Fine resolution where it matters, coarse elsewhere, with checks for mixing and for agreement across resolutions (X-121, appendices C and D)
- What it is: low-resolution runs use one particle per 3 x 3 x 3 Fourier particles (mass 27m) in a 10 Mpc sphere, for
  large-scale structure; a typical halo then has no more than about 100 particles (lines 8482-8486). High-resolution
  runs map Fourier particles one to one inside a chosen 2 Mpc sphere, 64 to 1 outside, intermediate between 2 and 3 Mpc
  (lines 8487-8489). More than one high-resolution sphere is chosen per low-resolution model, so "the same fragment of
  the universe is modelled using three distinct resolutions"; "on the scales on which all three resolutions are expected
  to be accurate, all of them yield comparable results" (lines 8490-8493). Haloes are checked for heavy particles that
  enter from the low-resolution region (lines 8529-8541, 9167-9168).
- Law: none stated.
- Sizes: 5,000-7,000 particles, 2-4 hours of Cray-1 CPU per run (line 8490); appendix D: 5,000-8,000 high-resolution
  particles in a 2 Mpc sphere, 1,000-2,000 heavier particles in a shell to 5 Mpc (lines 9133-9135); smoothing length 10
  kpc, "a fundamental limit on our resolution" (lines 8491, 9136-9137, 8562). Contamination rule: results from haloes
  with at most 10 % heavies by mass [the sign is garbled]; "only 10% of the analysed halos had more than 1 or 2 heavies"
  (lines 8537-8541). Appendix D: contaminated haloes "only near the boundaries of the high-resolution sphere" and
  excluded (lines 9167-9168).
- Conditions: the structure inside 10 kpc cannot be discussed (line 8562).
- Cannot do: none stated.
- Depends on: P15-24.
- Place: appendix C "Computer simulations" and "Halo density profiles"; appendix D section II; lines 8482-8541,
  9132-9168.

## P15-26. What is measured, on which objects, and how a trend is tested (X-121, appendix D)
- What it is: only dense haloes "with no visible substructure" are analysed, so they can be taken as single galactic
  haloes; angular momentum is computed about the centre of mass "for the region that contains 90% of the total bound
  mass" (lines 9180-9191). A trend of spin against density is tested by a power-law fit, its error and chi-squared, and
  the chance of the correlation arising from uncorrelated points (lines 9364-9369). The authors read the result as no
  strong dependence, "not to claim that such correlations do not exist" (lines 9370-9372).
- Law: lambda = |E|^(1/2) J / (G M^(5/2)) (spin parameter; lines 8632, 9063; exponents garbled).
- Sizes: overdensity above 160 (line 9181); haloes of about 100-1,000 particles (line 9191); mean lambda about 0.05,
  scatter 0.03 (eqs. 4-5, lines 9346-9360); fit exponent -1.4 with error 0.28, chi^2 per degree of freedom 4.42 over 43
  points, correlation coefficient 0.02, about 77 % chance from 43 uncorrelated points (lines 9368-9369). Parameter range
  0.2 <= Omega_0 <= 8.1, -2.75 <= n <= 1 (line 9194).
- Conditions: compared with another study's objects, less overdense (about 64) and with substructure (line 9190).
- Cannot do: "strong arguments only about the acquisition of angular momentum by halos and not about its subsequent
  evolution"; overdense future clusters were not followed through collapse (lines 9384-9387).
- Depends on: P15-23, P15-25.
- Place: appendix D sections II-III, Figs. 2-4; lines 9180-9388.

## P15-27. Tag particles at the end and trace them back; check a model by two partly independent tests (X-121, appendix D)
- What it is: at z = 0 (and again at z = 1.03) the bound particles within 100 kpc of a halo core are tagged in bins of
  binding energy and traced back to z = 5.25; the most bound occupied the cores of the sub-clumps that merged (Fig. 7,
  lines 9929-9934, 10004-10006). Five binding-energy bins measured at z = 5.25 and z = 0 in the energy-angular momentum
  plane show tightly bound particles become more bound and lose angular momentum, loosely bound ones gain it (Fig. 8,
  lines 10014-10019, 10051-10055). The model built on this is checked against two consequences (the gap in specific
  angular momentum between the galaxy types; the spin parameter of ellipticals); "While they are not completely
  independent (both of them involve rotation), passing of the first test does not automatically guarantee passing of the
  second one" (lines 10063-10078).
- Law: none stated beyond the bins.
- Sizes: three energy bins (Fig. 7) and five (Fig. 8); 1-sigma dispersion shown per bin (lines 10052-10053); a factor of
  about 10 in radius and in J/M in the consistency estimate (lines 10065-10067).
- Conditions: the simulations are dissipationless; the results apply to stars only "at least approximately", when the
  only interaction is gravitational (lines 10019-10021); dissipation and star formation are not in the code (line
  9334).
- Cannot do: the behaviour of gas that has not formed stars "is still a major unknown" (line 10079); the star formation
  efficiency is a "working hypothesis" (lines 10101-10103).
- Depends on: P15-23.
- Place: appendix D section V, Figs. 7-8; lines 9929-10089.

Appendix E (Salmon and Hogan 1986, MNRAS 221; lines 10212-10858) predicts the redshift correlations of quasar absorption
lines in cold dark matter models; its physical results and its similarity law for power-law spectra (eqs. 12-13, lines
10791-10821) are not written here. Its handling of error and its parallel run follow (P15-28 to P15-30).

## P15-28. Sort the error into kinds and estimate each by varying one choice at a time (X-121, appendix E)
- What it is: three kinds of error are named. Modelling uncertainties (number density of clouds, their radius, small
  differences in redshift sampling, different realisations of the same spectrum) are estimated "by varying each of these
  separately"; "only the latter causes a significant change in the signal" (lines 10259-10264). Systematic errors (orbits
  not accurate below the mesh scale; initial conditions not accurate below a few particles' mass) are checked by "the lack
  of any discernible trend with either particle number or length scale" (lines 10268-10272). Unbiased sampling error from
  a finite number of pairs (lines 10273-10274). The total is less than the signal in most models (lines 10274-10275). The
  figures show the largest and smallest estimate over all runs varying realisation, cloud radius, scale and particle
  number: "The true value is expected to lie between these curves" (lines 10579-10582, 10626-10629). Several independent
  "surveys" (sets of lines of sight) of each model give multiple entries in Tables 3-4 (lines 10657-10658).
- Law: background pair count for a Poisson number of objects per line of sight with parameter lambda: <n_pairs> =
  lambda^2 / 2; per velocity bin (lambda^2/2)(delta v / v_max), v_max = L H(z) / (2(1+z)); the correlation W is the
  fractional excess over this level (eqs. 9-11, lines 10546-10578).
- Sizes: cloud mass varied by a factor of 30 and cross-section by 16, scatter "usually less than a factor of 2" (lines
  10581-10582); diameters 50, 100, 200 kpc with "no significant differences" (lines 10528-10529); velocity splittings
  below 100 km/s omitted as unreliable from mesh effects (line 10580); models 04 and 05 with 21,952 and 262,144 particles,
  otherwise identical: differences between them "comparable to the differences within each model"; EdS5 and EdS6, same
  particle count, box 186 and 58 Mpc, likewise (lines 10662-10664, 10774); runs listed in Tables 1-2 (lines 10279-10364).
- Conditions: the range shown is also what real data give "if the number of pairs per QSO is not large compared to
  unity" (lines 10775-10776). "No entry signifies that we were not able to obtain reliable statistics" (lines
  10370-10371).
- Cannot do: few QSOs observed and few realisations simulated "puts restrictions on the accuracy of the comparison"
  (lines 10265-10266); line blending and other observational difficulties not discussed (lines 10266-10267); better data
  "will require more thorough exploration of parameter space and elimination of several residual sources of error"
  (lines 10842-10844).
- Depends on: P15-29.
- Place: appendix E sections 1 and 4, Tables 1-4, Figs. 1-2; lines 10259-10275, 10526-10664, 10774-10776.

## P15-29. The particle-mesh code: a force cut at the mesh size buys a large time step (X-121, appendix E)
- What it is: Poisson's equation is solved by FFT on a 64^3 periodic mesh with cloud-in-cell assignment; the force is
  "effectively cut-off at a comoving length scale equal to the mesh size (L/64), so that tight binaries cannot occur and a
  large time-step is numerically stable"; the price is that length scales below the mesh are not followed: against a
  finer code, "excellent agreement on large scales, but not on small scales" (lines 10507-10519). Initial conditions:
  64^3 Gaussian modes, Zel'dovich displacements from a cubic lattice ("the minimum possible noise"), computed with the
  same Poisson solver as the dynamics; velocities proportional to the displacements (growing mode) (lines 10471-10502).
- Law: div(delta x) = - delta rho / rho, solved as delta x = - grad(phi), del^2 phi = delta rho / rho (eqs. 3-5, lines
  10473-10495); Green's function from the 7-point Laplacian; leap-frog in p = (1+z)^(-1/2), dp = 0.033 (lines
  10514-10515).
- Sizes: the spectrum is realised reliably from L/N^(1/3) to L/2 (lines 10502-10503); start at z = 8, "safely in the
  linear regime" (lines 10503-10504).
- Conditions: valid only above the mesh scale (lines 10518-10519).
- Cannot do: short-range interactions (line 10519).
- Depends on: none.
- Place: appendix E sections 2-3; lines 10445-10519.

## P15-30. The same code on a 32-node hypercube (X-121, appendix E)
- What it is: several runs (EdS1-3, O1-O3) ran on the Caltech Hypercube with computation and storage spread over 32
  nodes joined as a five-dimensional hypercube (lines 10520-10522). The speed-up "is a measure of how effectively one is
  using the system" (lines 10522-10523).
- Law: speed-up = speed on one processor / speed on the multi-processor (line 10522).
- Sizes: 32 nodes, Intel 8086/8087, 256 Kbytes each; speed-up "in excess of 25", "the other seven being wasted in
  communication overhead, redundant calculation and/or idle time"; the next nodes more than 10 times faster with 16 times
  the memory (lines 10520-10525).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P15-29.
- Place: appendix E section 3; lines 10520-10525.

Appendix F (Salmon 1987, "CUBIX: Programming Hypercubes Without Programming Hosts", Second Conference on Hypercube
Multiprocessors; lines 10861-11029) is about the programming model of the machine, not about the tree code
(P15-31 to P15-34). Lines 11032-11082 are the thesis's reference list.

## P15-31. Control inverted: the parallel program drives a universal host that only serves requests (X-121, appendix F)
- What it is: in the usual style the host controls the cube: two programs, "often compiled with different compilers",
  and a change "often requires separate but coordinated changes to both the node program and the host program. The
  necessary coordination is a rich source of minor bugs"; each programmer reinvents a host-cube protocol; the result does
  not run on a sequential machine without being "glued" back together (lines 10887-10901). "All these deficiencies can be
  traced to a single source": the cube treated as a peripheral of the host (lines 10902-10905). In CUBIX the cube program
  sends tokens to the host requesting operating-system actions (open, close, read, write, clock); the host "does nothing
  more than read requests from the cube, act on them and return appropriate responses"; it is "unchanged from one
  application to the next" (lines 10912-10915). Cube subroutines have the same names and calling conventions as the host's
  system calls, so standard libraries (C Standard I/O) port to the cube (lines 10916-10921).
- Law: none stated.
- Sizes: none stated here (see P15-34).
- Conditions: "It is highly optimistic to think that a set of system calls designed for a sequential computer can be
  sufficient for use in a parallel environment without modifications or additions" (lines 10942-10943); the question to
  resolve is "How does one resolve the problem that different processors may need to do different things?" (line 10945).
- Cannot do: see P15-34.
- Depends on: P15-32, P15-33.
- Place: appendix F abstract and sections 1-3; lines 10866-10945.

## P15-32. Loosely synchronous programs: identical calls everywhere, or explicit per-node data in processor order (X-121, appendix F)
- What it is: in crystalline programs (uniform across processors, loose lock-step, a rendezvous at every communication)
  a system call must be made in all processors at the same time with identical arguments, when all channels are free;
  "disparate requests from different nodes" are "declared to be in error" (lines 10951-10956). For distinct data two
  calls are added: mread and mwrite, called loosely synchronously with per-node arguments; node 0's bytes come first,
  then node 1's, and so on (lines 10957-10962). Streams carry a multiplicity, singular or multiple (fmulti, fsingl);
  output to a multiple stream is buffered and need not be synchronous, but flushing must be explicit and synchronous and
  shows each processor's buffer "in order of increasing processor number" (lines 10963-10981). Multiple input: each node
  reads as much as it needs and passes control to the next node in sequence (lines 10982-10985).
- Law: the rules as stated above.
- Sizes: none stated.
- Conditions: input cannot be buffered like output because "the data must be available to the program when the input
  routine returns" (lines 10982-10983).
- Cannot do: none stated.
- Depends on: P15-31.
- Place: appendix F section 3.1; lines 10951-10985.

## P15-33. Asynchronous programs: independent processes, private file offsets, append mode with tagging (X-121, appendix F)
- What it is: in amorphous programs each processor is treated as a separate process, with no singular I/O and no
  synchronisation rules (lines 10986-10989). The host can be swamped "if every node were to simultaneously request the
  same resource" (lines 10989-10990). Each processor keeps its own offset into a file and sends it with every request, so
  the host seeks before reading or writing; each processor controls where each byte goes, and with care "output is
  repeatable, so that the order of the data in output files does not depend on tiny variations in processor speed"
  (lines 10994-11002). Append mode guarantees "that data will not be lost because of several processors writing to the
  same offset" and works for terminals, but "each record in the file must usually be tagged to indicate its originator";
  an automatic tagging and table of contents is "under development" (lines 11004-11007).
- Law: none stated.
- Sizes: "a limit of about twenty simultaneously open files"; the host remembers open files and does not reopen them,
  so a program "usually cannot open a different file for each processor" (lines 10991-10993).
- Conditions: private offsets need "considerable care on the part of the programmer to keep processors using the same
  file from destroying one another's data" (lines 11000-11001); multiple pointers make no sense for append-only devices
  such as terminals (lines 11002-11003).
- Cannot do: as in Conditions.
- Depends on: P15-31.
- Place: appendix F section 3.2; lines 10986-11007.

## P15-34. What the inversion costs: every node carries the sequential code (X-121, appendix F)
- What it is: users found CUBIX "vastly simpler than the old host-cube protocols"; several programs compile and run
  unchanged on a sequential machine and on the hypercube (lines 11009-11012). "CUBIX's most significant drawback seems to
  be the increased code size in node programs": work once done on the host, and library routines such as printf, must be
  in every node, which reduces space for data (lines 11013-11016). Remedy used: filters through UNIX pipes before and
  after the cube; a later version might let cube programs call application routines linked into the host (lines
  11017-11019).
- Law: none stated.
- Sizes: printf's code and data "about 6 kbytes on each node" (line 11016); in use since early 1986 (crystalline),
  amorphous version about six months later; on Caltech Mark II and Mark III, Intel iPSC and NCUBE (lines 11009-11010).
- Conditions: "it is not any slower to perform inherently sequential tasks simultaneously in many processors, a copy of
  the code must reside in each processor" (lines 11013-11014).
- Cannot do: none stated beyond the code-size cost.
- Depends on: P15-31.
- Place: appendix F sections 4-5; lines 11008-11029.
