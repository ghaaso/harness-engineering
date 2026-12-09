# The Barnes-Hut tree code: account for the redo round (reader 4, Opus, 2026-12-08; partial)

In the field's own terms only; nothing carried over to software. The base is the round-2 field file
`research-tree/build/units/context-tree-2/FIELD-BARNES-HUT.md` (BH1-BH7 and "What the texts do not give"), read in
full before this was written. This account adds two texts of group 3, each with its entry in `SOURCES-INDEX-TREE.md`
part 2: **TG** = Barnes, "Treecode Guide" for treecode 1.4 (the author's guide, read whole; its C sources not read);
**G2** = Springel 2005, GADGET-2, sections 3, 3.1-3.1.3 and 4.2 only. Partial: the rest of group 3 for this field
(the guide's sources; Salmon's thesis for BH-3; Dehnen 2002 and 2014; the block time-step paper) is unread.
**How each size is known:** read in the text named, at the place in its entry; G2's figures are from simulations.

## 1. Mechanisms, with law, sizes, dependencies and limits

**BT-A. The opening rule is set per cell when the cell is summarised, and tested against a volume.** Each cell is
given a squared critical radius when its mass and centre are computed; three rules are offered: the author's default,
"extra careful with cells having relatively off-center mass distributions", Salmon and Warren's rule from the
largest distance of a member from the centre, and the 1986 angle rule (TG 5). The test compares the cell with the
whole volume of the node being walked: the nearest point of that volume must lie beyond the critical radius. A
quick variant accepts any cell that does not touch the volume. Quadrupoles "significantly improve the accuracy ...
at a fairly modest computational cost" (TG 5).

**BT-B. One walk serves all the bodies in a cell: shared interaction lists.** Neighbouring bodies have similar lists,
so one recursive scan keeps a list per level that serves every body below; a shared list is somewhat longer than a
tailor-made one for the same accuracy. *Sizes:* tree codes usually spend about half their time searching; with shared
lists 90-95 % goes to summing them; about twice as fast as the 1986 code at fixed accuracy; "more robust" on
"perverse" distributions (TG 2). *Depends on:* bodies in one cell needing nearly the same coarse view of the far
tree.

**BT-C. An opening rule relative to the answer's size, with a geometric guard.** A node is used if its estimated
truncation error, G M / r^2 x (l/r)^2, is at most alpha times the particle's total acceleration at the last step
(G2 4). The typical relative error then stays roughly constant; opening angles shrink where large pulls cancel and
grow where matter clusters. *Sizes:* at equal cost the relative rule gave "somewhat more accurate forces" at the
99.9th and 50th percentiles (tolerances 0.0005-0.02 against angles 0.3-0.8; 200-4,000 interactions per particle;
one galaxy-collision model). *Cannot:* at the first step there is no last acceleration (the angle rule is used, then
forces recomputed); and it could accept a node that contains the particle, where the error is unbounded. *Guard:*
open the node unless the particle lies outside a box 20 % larger than it on every axis (|r_k - c_k| > 0.6 l), at "an
acceptably small increase" of cost (G2 5).

**BT-D. What a node must hold, and in how little memory.** For the walk an internal node needs only the link to its
first child (if opened), the link to the next node (if accepted), mass, centre and side: the build's 8 child
indices are overwritten by these ("threading"; TG 4; G2 2). *Sizes:* 0.3 N internal nodes for a nearly uniform
distribution, about 0.65 N when clustered (oct-tree; a binary tree needs about N); about 21 bytes per particle at
4 bytes per variable (G2 1, 2). *Higher order:* larger opening angles, fewer interactions, dearer evaluation, build
and storage: performance "forms a broad maximum" in the order, its place set by implementation details (G2 1).

**BT-E. Keeping the tree current: rebuild every step, or update.** The author's code rebuilds the tree for every
force calculation (TG 7); the round-2 texts did the same (14 of 114 s of a step; BH2). G2 updates the tree
dynamically, which monopoles make "consistent with the time integration"; neglecting how higher moments change in
time "introduced a time asymmetry" with possible secular errors; with a wide range of steps "the tree construction
overhead would become dominant unless such dynamic tree update methods can be used" (G2 3). The update's procedure
is not in the sections read.

**BT-F. Individual time steps.** Steps in a power-of-2 hierarchy below a global step; a particle may move down at any
time, up only when synchronised; the whole system is drifted to each synchronisation point and only the particles
due are kicked; tree forces for a subset cost in proportion to the subset's size, as long as tree building does not
dominate (G2 8). The force is split: a far, slowly varying part for all particles on a long step, a near part
subcycled (G2 8; the round-2 file's BH7 on splitting by scale). *Cannot:* not formally symplectic with individual
steps; justified only in the collisionless limit; changing steps breaks time symmetry, and a kick-drift-kick order
grows energy error four times more slowly than drift-kick-drift on an eccentric orbit (G2 8).

**BT-G. A correction with a different law of distance gets its own walk.** The periodic-image correction is tiny
near the particle and large near half the box; done in the main walk it doubled the cost; done in its own walk,
opened finely only where large, its overhead fell "significant[ly]" (G2 7). The same tree serves neighbour search
by an overlap test, with each node carrying the largest search radius below it (G2 6).

## 2. Round-2 mechanisms with what these texts add

| round-2 | sizes or conditions added | place |
|---|---|---|
| BH1 a summary stands for a far group | the error can be made "arbitrarily close" to zero by walking lower | G2 3.1 |
| BH2 tree and bottom-up summaries; rebuilt each step | 0.3 N to 0.65 N internal nodes; about 21 bytes per particle; dynamic update with monopoles, needed when step ranges are wide | G2 1-3 |
| BH3 the walk and its angle | shared lists per cell; theta 1.0 in the author's test (4,096 bodies, 1.2 min at 500 MHz); 200-4,000 interactions per particle in G2's tests | TG 2, 7; G2 4 |
| BH4 the simple test's unbounded worst case and the remedy | per-cell critical radius from the mass's offset; relative rule plus the 20 % box guard | TG 5; G2 4, 5 |
| BH5 thin summary at many nodes against thick at few | order against performance "a broad maximum" | G2 1 |
| BH6 many workers | order bodies as the walk meets them and give each processor a contiguous block by estimated work | TG 3 |
| BH7 splitting by scale; far part refreshed less often | far force on a long step for all particles, near force subcycled per particle | G2 8 |
| gaps: updating; individual steps | now named and in part described (BT-E, BT-F) | G2 |

## 3. What is unread

Index part 1 for this field: the treecode sources (`treeload.c` holds the default rule's formula), `barnes2026-
treecode2`, `beatson-greengard-fmm-short-course`, the two Bindel lectures, `dehnen2002`, `dehnen2014`,
`fmm-encyclopedia-2012`, `makino-etal2006-blocktimesteps`, `salmon1991-thesis` (BH-3), `trenti-hut2008-nbody-review`,
`umd-astr415-class21-treecodes`, and G2's other sections (3.2 TreePM, 4.1, 5 on Peano-Hilbert division, 7 timing).
Not had: the 1986 paper and Salmon and Warren 1994 (BH-2; the owner).
