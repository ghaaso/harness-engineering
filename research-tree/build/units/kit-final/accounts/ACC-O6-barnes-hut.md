# ACC-O6, the Barnes-Hut tree code: the three C sources of the treecode guide (reader O6, step 2 of the kit's final-design round)

In the field's own terms only; no judgment, no design. Existing account: `research-tree/build/units/kit-redo/FIELD-TREE-barnes-hut.md`
(BT-A to BT-G, from the guide, "TG"). It names the sources as unread and says the default opening rule's formula is in
`treeload.c` (setrcrit). Entries here add what the code shows beyond the guide or differently. The texts are source code
by Joshua E. Barnes (treedefs.h and treeload.c copyright 1999, treegrav.c 2001), treecode version 1.4. Places are line
ranges of the plain copies in `research-runs\kit-redo-2026-12-07\tree\barnes-hut\barnes-treecode-guide\`.

| id | key | file | lines in plain copy | lines read | entries |
|---|---|---|---|---|---|
| X-111 | barnes-treecode-guide | text-treedefs.h.txt | 123 | 1-123 | O6-1 |
| X-111 | barnes-treecode-guide | text-treeload.c.txt | 319 | 1-319 | O6-2 to O6-8 |
| X-111 | barnes-treecode-guide | text-treegrav.c.txt | 268 | 1-268 | O6-9 to O6-14 |

(The guide itself, `text-treeguide.txt`, was read whole in the earlier round and is not read here.)

## O6-1. One node header for bodies and cells; a cell's child table and its quadrupole share memory (treedefs.h; adds to BT-D)
- What it is: every node, body or cell, begins with the same record: "type" (BODY 01 or CELL 02), an "update" flag
  ("status in force calc"), "mass", "pos" and "next" ("link to next force calc"). A body adds velocity, acceleration
  and potential. A cell adds "rcrit2" ("critical c-of-m radius^2", absent when compiled QUICKSCAN), "more" ("link to
  first descendent") and a union of "subp[NSUB]" ("descendents of cell") and "quad" ("quad. moment of cell"): the build
  uses the child table, the walk uses the quadrupole in the same memory.
- Law: "#define NSUB (1 << NDIM) /* subcells per cell */" (line 55). Global parameters: theta ("force accuracy
  parameter", absent under QUICKSCAN), options, usequad, eps ("density smoothing parameter"); tree globals root, rsize
  ("side-length of root cell"), ncell, tdepth ("count of levels in tree"), cputree; force globals actmax ("maximum length
  of active list"), nbbcalc, nbccalc ("total body-body" and "body-cell interactions"), cpuforce.
- Sizes: NSUB = 2^NDIM (8 in three dimensions); two type codes.
- Conditions: the file serves treeload.c and treegrav.c only, "this file does not provide definitions for other parts of
  the N-body code" (lines 7 to 8).
- Cannot do: none stated.
- Depends on: O6-7 (threading), O6-8 (quadrupole written over the child table).
- Place: text-treedefs.h.txt lines 15 to 120.

## O6-2. The build in one pass: reclaim, size the root, insert, summarise, thread (treeload.c, maketree)
- What it is: each call rebuilds the whole tree: flush the old tree (O6-3); allocate the root and set its midpoint to
  the origin; expand the root to fit (O6-4); insert every body (O6-5); read the option flags; summarise bottom-up
  (O6-6, which also sets the opening radii, O6-7); thread, then quadrupoles if asked (both O6-8). The CPU time of the
  whole is stored as cputree.
- Law: order of calls, lines 47 to 65. "can't have both at once": options bh86 and sw94 together are an error (lines 54
  to 57).
- Sizes: MAXLEVEL 32, "max height of tree" (line 32); per-level histograms of cells and subnodes, cellhist and subnhist
  (lines 34 to 35, 59 to 60).
- Conditions: none stated.
- Cannot do: none stated in the code.
- Depends on: O6-3 to O6-8.
- Place: text-treeload.c.txt lines 15 to 66.

## O6-3. Cells are recycled through a free list, not freed (treeload.c, newtree and makecell)
- What it is: at a rebuild the old tree's cells are walked along the threaded links (More to go down into a cell, Next
  to skip a body) and each cell is pushed on the front of a free list; the root is set to null and the cell count to 0.
  A new cell is taken from the front of the free list; only when the list is empty is a new one allocated. Each new cell
  is typed CELL, its update flag cleared and its NSUB children set empty.
- Law: as stated (lines 77 to 89, 101 to 112).
- Sizes: none stated.
- Conditions: nothing to reclaim on the first call (static firstcall, lines 74, 86 to 87).
- Cannot do: none stated.
- Depends on: O6-7 (the walk of the old tree uses its threaded links).
- Place: text-treeload.c.txt lines 68 to 113.

## O6-4. The root grows by doubling and is never shrunk (treeload.c, expandbox)
- What it is: find the largest distance of any body from the root's midpoint along any axis; double the root's side
  until it is at least twice that distance. "The size is doubled at each step to take advantage of exact representation
  of powers of two."
- Law: "while (rsize < 2 * dmax) rsize = 2 * rsize;" (lines 134 to 135).
- Sizes: factor 2 per step.
- Conditions: rsize is a global kept between builds and only ever doubled in this file; nothing here reduces it (lines
  121 to 136; no other assignment in treeload.c).
- Cannot do: none stated.
- Depends on: none.
- Place: text-treeload.c.txt lines 115 to 136.

## O6-5. Insertion: descend to an empty slot; split a slot that holds a body (treeload.c, loadbody and subindex)
- What it is: from the root, compute the child index of the body; while that slot is occupied, if it holds a body,
  make a new cell at the slot, its midpoint offset from the parent's by a quarter of the parent's side on each axis,
  put the old body into it, and link the cell in; then descend one level and halve the size. Store the body in the
  first empty slot. Two bodies at the same position are an error.
- Law: midpoint of a new cell, "Pos(q)[k] + (Pos(p)[k] < Pos(q)[k] ? - qsize : qsize) / 4" (lines 159 to 160); child
  index, "if (Pos(q)[k] <= Pos(p)[k]) ind += NSUB >> (k + 1)" (lines 182 to 183), one bit per axis.
- Sizes: none beyond the quarter offset and halving.
- Conditions: "loadbody: two bodies have same position" stops the run (lines 155 to 156).
- Cannot do: coincident bodies.
- Depends on: O6-4.
- Place: text-treeload.c.txt lines 138 to 185.

## O6-6. Bottom-up summary: mass, centre of mass, the update request, and a structural check (treeload.c, hackcofm)
- What it is: recursively, for each occupied child: summarise it first if it is a cell; "propagate update request"
  upwards ("Update(p) |= Update(q)"); add its mass; add its mass-weighted position. Divide by the total mass for the
  centre of mass; a massless cell uses its geometric centre "for now". If the centre of mass lies outside the cell, stop
  with "tree structure error". Then set the cell's critical radius (O6-7) and replace the cell's stored position, until
  now its geometric midpoint, by its centre of mass. Records the deepest level (tdepth) and counts per level.
- Law: as stated (lines 199 to 226).
- Sizes: none stated.
- Conditions: the check is cmpos[k] < Pos(p)[k] - psize/2 or Pos(p)[k] + psize/2 <= cmpos[k] (lines 219 to 222).
- Cannot do: none stated.
- Depends on: O6-5; feeds O6-7 and O6-10 (a cell's update flag says whether any body below needs new forces).
- Place: text-treeload.c.txt lines 187 to 227.

## O6-7. The opening radius, set per cell at summary time: the four rules with their formulas (treeload.c, setrcrit; the formula BT-A lacked)
- What it is: each cell gets a squared critical radius from its centre of mass cmpos, its geometric midpoint and its
  side psize; the walk opens the cell when the node being walked comes within it (O6-11).
- Law (lines 241 to 255, as written):
  - "if (theta == 0.0) /* if exact calculation */ Rcrit2(p) = rsqr(2 * rsize); /* then always open cells */"
  - Salmon and Warren ("sw94"): for each axis, d = cmpos[k] - Pos(p)[k] + psize/2 ("get dist from corner"); bmax2 +=
    rsqr(MAX(d, psize - d)); "Rcrit2(p) = bmax2 / rsqr(theta); /* use max dist from cm */". That is, the largest distance
    from the centre of mass to a corner of the cell, divided by theta.
  - the 1986 rule ("bh86"): "Rcrit2(p) = rsqr(psize / theta); /* then use size of cell */".
  - the default ("new criterion"): d = distance of the centre of mass from the cell's geometric centre ("find offset from
    center"); "Rcrit2(p) = rsqr(psize / theta + d); /* use size plus offset */".
- Sizes: theta = 0 forces every cell open (radius twice the root's side).
- Conditions: the rule is chosen by option keywords "bh86" or "sw94", default otherwise; both at once is an error
  (O6-2). Not compiled under QUICKSCAN (lines 223 to 225, 229).
- Cannot do: none stated.
- Depends on: O6-6 (needs the centre of mass before the position is overwritten: setrcrit is called with cmpos while
  Pos(p) is still the geometric midpoint, lines 224 to 226).
- Place: text-treeload.c.txt lines 229 to 256.

## O6-8. Threading and quadrupoles (treeload.c, threadtree and hackquad; adds to BT-D)
- What it is: (a) threading: from the root with "next stop" null; each node's Next is set to its next stop; a cell's
  occupied children are listed in index order, More points to the first, and each child is threaded with the following
  child as its next stop, the last with the parent's next stop. A walk then needs only More (descend) and Next (skip).
  (b) quadrupoles, computed bottom-up after threading: for each occupied child, recurse first if it is a cell, take dr =
  child position minus cell position (both centres of mass), and add Mass(child) x (3 dr dr - I dr.dr), plus the
  child's own quadrupole if it is a cell. "this routine is coded so that the Subp() and Quad() components of a cell can
  share the same memory locations": the child pointers are copied "to safety" first, then the moment is cleared and
  written over them.
- Law: "MULMS(tmpm, drdr, 3.0); SUBM(tmpm, tmpm, Idrsq); MULMS(tmpm, tmpm, Mass(q)); ... ADDM(tmpm, tmpm, Quad(q))"
  (lines 311 to 315).
- Sizes: desc table of NSUB+1 entries (line 268).
- Conditions: quadrupoles only if usequad (line 63).
- Cannot do: after hackquad the child table of a cell is gone; the tree is walked by links only.
- Depends on: O6-1, O6-6.
- Place: text-treeload.c.txt lines 260 to 318.

## O6-9. Sizing the walk's lists in advance from the tree's depth and theta (treegrav.c, gravcalc)
- What it is: before the walk, two arrays of the same length are allocated: the active list (nodes being tested) and the
  interaction array (cells copied in from the front, bodies from the back, O6-10). The length is estimated from the
  tree's depth and the opening parameter; the walk starts with the root alone on the active list; CPU time is measured
  "less alloc". Counters of the longest active list and of body-body and body-cell interactions are kept.
- Law: "actlen = FACTIVE * 216 * tdepth; /* estimate list length */" and, unless QUICKSCAN, "actlen = actlen *
  rpow(theta, -2.5); /* allow for opening angle */" (lines 47 to 50).
- Sizes: FACTIVE 0.75, "active list fudge factor" (line 29); 216 per level of depth; theta to the power -2.5.
- Conditions: overflow is an error, "walktree: active list overflow", checked leaving room for NSUB more (lines 77, 86
  to 87).
- Cannot do: the estimate is not adaptive; exceeding it stops the run.
- Depends on: O6-6 (tdepth).
- Place: text-treegrav.c.txt lines 26 to 62.

## O6-10. The walk: one active list per level of the walked node, inherited by its children (treegrav.c, walktree; adds to BT-B)
- What it is: the walk descends the tree's own nodes p, carrying an active list of nodes still to be decided for every
  body inside p. Only if p's update flag is set (some body below needs new forces) is anything done. For each node on
  the active list: a cell that passes the test (O6-11) is copied (mass, position, quadrupole) onto the interaction list;
  a cell that fails has its children appended to a new active list; a body other than p itself is copied to the body
  part of the interaction array. If the new active list is not empty, the walk goes down to p's children with it (O6-12);
  if it is empty, p must be a body ("walktree: recursion terminated with cell" otherwise) and its force is summed from
  the lists (O6-13). The interaction list built at a level is shared by everything below: deeper levels append after
  it; siblings reuse the same space beyond it.
- Law: lines 75 to 107 as described.
- Sizes: none beyond O6-9.
- Conditions: a subtree whose update flag is clear is skipped whole (line 75).
- Cannot do: none stated.
- Depends on: O6-6, O6-9, O6-11, O6-12, O6-13.
- Place: text-treegrav.c.txt lines 64 to 108.

## O6-11. The acceptance test: the critical radius against the walked node's whole volume, plus a no-touching guard (treegrav.c, accept)
- What it is: two compiled forms. QUICKSCAN: "quick criterion accepts any cell not touching cell p": accept if on any
  of the three axes the cell's centre is farther than 1.5 psize from p's midpoint. Standard: "accepts cell if its
  critical radius does not intersect cell p, and also imposes above condition": compute the squared shortest distance
  from the cell's centre of mass to p's cube, and the largest axis distance; accept only if both hold.
- Law: "return (dsq > Rcrit2(c) && dmax > ((real) 1.5) * psize);" (lines 157 to 158), with dsq the sum over axes of
  (|dk| - psize/2)^2 for positive terms, dmax = max(psize, max |dk|) (lines 145 to 156).
- Sizes: 1.5 psize adjacency bound (lines 120, 158).
- Conditions: the QUICKSCAN form tests axes 0, 1, 2 explicitly (three dimensions written in, lines 121 to 129).
- Cannot do: none stated.
- Depends on: O6-7.
- Place: text-treegrav.c.txt lines 110 to 161.

## O6-12. A body met before the list is exhausted is walked down a virtual tree (treegrav.c, walksub)
- What it is: going down from p: if p is a cell, recurse into each child along More and Next, each with half the size
  and its midpoint offset by a quarter of p's side. If p is a body and nodes remain undecided, "extend virtual tree": the
  body is treated as lying in a sub-cube of half the size, midpoint moved a quarter-side toward the body, and the walk
  continues with the same body until the active list empties.
- Law: "poff = psize / 4"; "nmid[k] = pmid[k] + (Pos(q)[k] < pmid[k] ? - poff : poff)" (lines 175, 179 to 180, 185 to 186).
- Sizes: none beyond.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O6-10.
- Place: text-treegrav.c.txt lines 163 to 190.

## O6-13. The force sum, with softening and an optional quadrupole term (treegrav.c, gravsum, sumnode, sumcell)
- What it is: for a body p0, sum cell interactions (with quadrupoles if usequad, else monopoles), then body
  interactions (monopoles); store potential and acceleration; add the counts of body-body and body-cell interactions.
- Law (monopole, lines 229 to 238): dr2 = |dr|^2 + eps^2 ("add standard softening"); drab = sqrt(dr2); phi_p =
  Mass/drab; potential -= phi_p; acc += dr x phi_p/dr2. Quadrupole addition (lines 260 to 265): drqdr = dr.Q.dr, qdr =
  Q.dr; dr5i = 1/(dr2^2 x drab); "phi_q = ((real) 0.5) * dr5i * drqdr"; potential -= phi_p + phi_q; mr3i += 5 phi_q /
  dr2; acc += dr x mr3i - qdr x dr5i.
- Sizes: none stated.
- Conditions: the same softening eps applies to cells and bodies (lines 229, 253).
- Cannot do: none stated.
- Depends on: O6-8, O6-10.
- Place: text-treegrav.c.txt lines 192 to 267.

## O6-14. What the code measures about itself (treeload.c, treegrav.c)
- What it is: build time (cputree), force time excluding allocation (cpuforce, "store CPU time w/o alloc"), the longest
  active list reached (actmax), body-body and body-cell interaction totals (nbbcalc, nbccalc), cell count (ncell), depth
  (tdepth) and per-level histograms of cells and subnodes.
- Law: none. Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O6-2, O6-9, O6-13.
- Place: text-treeload.c.txt lines 34 to 35, 47, 65, 199 to 205; text-treegrav.c.txt lines 53 to 59, 98, 214 to 215.
