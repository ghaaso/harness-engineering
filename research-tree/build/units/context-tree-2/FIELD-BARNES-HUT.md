# Field file: the Barnes-Hut tree code (second refuter, session 8a680352, 2026-12-02)

This file takes the place of the first refuter's stub, which held nothing from the texts. The three things the stub
said to look for are answered in BH4 (what bounds a summary's error, and where the simple rule fails), BH2 (what it
costs to keep a summary current) and BH1 with BH7 (what kind of question a summary can answer).

**Read by me, in full** (texts under `research-tree/build/teaching/context-tree/barneshut-*`; sources and sizes in
`FETCH-D.md`): Demmel, course notes of a university course on parallel computing, two lectures on hierarchical
methods ("DM1", "DM2", by section title); Springel 2014, lecture notes, sections 2.5 and 4.4 to 4.5 ("SP"); Dehnen
and Read 2011, a review, section 3.5 ("DR"); Warren and Salmon 1993, the paper on the hashed tree with its section
on error bounds ("WS"). Every line of the four `text.txt` files was read. Defects of the extracted text: DM lost
every passage that followed a less-than sign; I read those passages in the saved source page instead (the test
itself, the count of boxes per level, the two conditions of DM2's "locally essential tree"). WS's error-bound
equation is garbled; I have its meaning from the paper's own four sentences in words, not its formula.
**Statements below are paraphrases with their place; nothing is quoted from the texts except single terms.**

**Scope test (rule 8).** The task needs from this field: what an inner node stores and how; the rule for opening a
node and what it controls; what bounds the error and where the simple rule fails; the cost; what the method cannot
answer; and what keeping the summaries current costs. Course notes, lecture notes, a review and the paper with the
error analysis cover these; the last item only thinly. Passed, with the gaps listed at the end; nothing more was
fetched.

His words: "An internal node stores a summary: total mass and center. You open the node only when that summary's
error is too big for the answer you need"; "internal pages carry an error-bounded aggregate, and the decision to
descend is an accuracy budget, not a rule that you always chase pointers to the leaves".

## Mechanisms

**BH1. Why a summary can stand in for a group at all.**
The force on each body is a sum over all the others, so the plain cost is the square of the number of bodies. A
far group seen under a small angle acts almost as one body holding the group's whole mass at its centre of mass
(the notes' picture: a galaxy seen as one dot; the earth taken as a point). Formally the group's field is written
as a series around its centre: the first term is the total mass, the next vanishes when the centre is the centre
of mass, further terms correct for the group's shape. The error of stopping early is of the size of the first term
left out, and falls as a power of the group's size over its distance.
*Rests on:* (a) the wanted answer is a sum, and the contribution of a set is the sum of its members'
contributions; (b) each contribution falls off smoothly with distance, so the far members of a group contribute
almost alike; (c) the quantity is itself an estimate: DR opens by saying the force in these simulations is only
ever an estimate, so a cheaper approximate method is in order, and WS calls such simulations statistical.
*Cannot:* serve near neighbours (DR, figure 7: forces between close neighbours mostly cannot be approximated); the
series holds only outside the sphere that contains the group.
*Place:* DM1 "How to reduce the number of particles"; DM2 "Multipole expansion"; SP 4.4.1; DR 3.5 opening, 3.5.1
with figure 7; WS 1.
*Without the field's words:* when the answer is a sum of many contributions that vary smoothly with distance, a
far group of contributors can be replaced by a few numbers computed from the group, with an error that falls as a
power of the group's size over its distance.
*For sessions, this needs:* a question whose answer is an aggregate over many items, and a measure of distance
under which far items contribute alike. A question about one particular item is not of this kind.

**BH2. The tree, and summaries made from the bottom up.**
Space is cut into four (or, in three dimensions, eight) equal boxes, and each box again, until a box holds one
body or a few; empty boxes are not stored. The tree is therefore deep where bodies crowd and shallow where they
are few, and the texts say it adapts by itself and does not slow down when bodies cluster. Every node stores the
total mass and the centre of mass of all below it, computed children before parent: the parent's mass is the sum,
its centre the weighted mean. One pass does it, at a cost in proportion to the number of nodes. The further terms
of BH1's series are passed upward the same way.
*Rests on:* summaries that compose: a parent's is computed from its children's alone, without going back to the
leaves.
*Cannot:* stay valid when bodies move. In these texts the whole tree is built and summarised again at every time
step; in the one run WS reports, the cutting-up and the build were 14 of 114 seconds of a step, and 29 of 160 once
the bodies had clustered. DM notes that the tree changes little between steps when bodies move slowly, and uses
that only to estimate work. None of the four texts teaches updating a summary in place.
*Place:* DM1 "Quadtrees and Octtrees", "The Barnes-Hut Algorithm" steps 1 and 2; SP 4.4.2; DR 3.5.1; WS 3.2, 4.
*Without the field's words:* partition the items by position, recursively, until a cell holds one; store at each
cell a small fixed summary of everything below it; compute it in one pass from the leaves, each parent from its
children.
*For sessions, this needs:* a summary that composes for the kind of content held, and a price for keeping it
current when what lies below changes (here paid by rebuilding all of it, every step).

**BH3. The walk: at each node, take the summary or open it, for each asker separately.**
For one body the walk starts at the root. If the node's size divided by its distance from the body is under a
set angle, the node's summary is used and that branch is finished; otherwise the node is opened and each child is
treated the same way. The angle is commonly a little under one. As it goes to zero the method becomes the exact
sum. The set of nodes used is different for every body: fine close by, coarse far off (DR, figure 5). Per body
the cost is about the depth of the tree, so the whole costs the number of bodies times its logarithm; SP's estimate
of the nodes used per body goes as one over the angle cubed. With total mass and centre only, SP's estimate of the
total error goes as the angle to the power 3.5, about the inverse of the work spent.
*Place:* DM1, the routine for step 3 (inequalities read in the source page); SP 4.4.3, 4.4.4; DR 3.5.1; WS 2.1.
*Without the field's words:* one stored tree serves every asker at the fineness that asker needs; at each node one
test on stored numbers (the node's size, the asker's distance) decides between the stored summary and one level
down; one setting trades error for work, with the exact answer at one end.
*For sessions, this needs:* a distance between the one who asks and a stored node; a threshold that can be set per
question; and a program that runs the test, since in the field the test is a computation and never the asker's
own impression.

**BH4. What the simple test bounds, what it does not, and what a real bound takes.**
- The size-over-distance test is geometric. It limits the error of each single use relative to that use. The
  error of the answer is dominated by the few uses of large nodes, and DR concludes that a better test balances
  the errors and is not geometric (for example an angle that depends on the node's mass).
- Its worst case: WS reports from the authors' own analysis that for the usual angles the worst-case error can be
  large and is in fact unbounded; DM tells its students the method can be much worse than its usual one per cent.
  DR's footnote gives the classic failure: early programs took the box's side as the node's size, which does not
  bound how far a body in the box can lie from the centre used, and the forces could be wildly wrong: the fault
  known as the "exploding galaxies" bug.
- A test that knows nothing of what a node contains has to assume the worst arrangement of its content. WS's
  point is that such a test spends too much accuracy on almost every use, and the spending is wasted, because the
  few uses that do come near the worst case still spoil the total.
- The remedy WS gives: each node carries, besides its summary, a few more numbers on how its content is spread
  (moments of the distribution, the largest distance of a member from the centre), made in the same upward pass at
  little cost. From these and an error tolerance stated as an absolute amount, a critical distance is computed once
  per node; the test becomes whether the asker is farther away than that. The bound says, in the paper's words
  restated: a use is more accurate when the distance is larger, the node smaller, more terms are kept, and the
  terms left out are smaller. The tolerance can then be set anywhere between a few per cent and the machine's
  precision, and may differ from asker to asker.
- Its price: which nodes an asker will need can no longer be worked out ahead of the walk, which is why the same
  paper fetches nodes on demand (BH6).
*Place:* DR 3.5.1, footnote 16 and "practical considerations" 1 and 3; WS 2.2 and the opening of 3; DM1.
*Without the field's words:* a stored summary is safe to use only if the node also stores how wrong it can be for
an asker at a given distance. A rule that looks only at the node's size and the asker's distance bounds each use
against itself and nothing about the total. A rule blind to the content must be set for the worst case, wastes
effort everywhere else, and is still spoiled by the few bad cases.
*For sessions, this needs:* for each stored summary, numbers from which the error of using it for a given question
can be bounded, and a tolerance stated in the terms of the answer.

**BH5. Accuracy can be bought two ways: more nodes of a thin summary, or a thicker summary at fixed nodes.**
DM2's contrast: this method keeps a small fixed amount per box and varies which boxes are used with the accuracy
wanted; the fast multipole method keeps more per box, as much as the accuracy wanted requires, and uses a fixed set
of boxes. That method also summarises at the asker's end: the far world as felt inside a box is worked out once
for the box and handed down from parent to child, so boxes deal with boxes. It has a stated worst-case bound, met
by keeping enough terms, and its total work is proportional to the number of bodies. Its limits in the texts: no
gain when a single asker asks (DR); the work per box-to-box step rises steeply with the number of terms, more so
in three dimensions (WS); harder to spread over machines, and much of its advantage goes when bodies are advanced
on individual time steps (SP).
*Place:* DM2 "The Fast Multipole Method" to "Complexity"; WS 2.1; DR 3.5.1; SP 4.4.3.
*Without the field's words:* the far world can be summarised once for a whole group of askers that sit together
and handed down to each; that pays only when all of them ask.
*For sessions, this needs:* many askers in nearly the same position, if a shared summary of the far world is to
pay.

**BH6. Many workers on one tree: who needs which part, and how to get it without waiting.**
Each worker owns a region carrying an equal share of the work, not of the bodies; the work per body is taken from
the count of the previous step. A worker needs the whole tree only in a reduced form, fine near its own region and
coarse elsewhere (DM2's "locally essential tree"); the holder of a part can work out what another worker needs of
it knowing only that worker's region. WS replaces pointers by keys: a node's key is computed from its position and
level, a parent's or child's key by simple arithmetic, so any node can be fetched directly without a walk from the
root and from whichever machine holds it; the top levels, the ones asked for most, are shared with all workers at
the start. A node that is not at hand during a walk is marked as asked for and put aside, and the worker goes on
with what it has or with another walk; waiting on each request is what the paper rules out. Regions are kept in one
piece because nearby nodes are used far more than distant ones, which also makes a cache of fetched nodes pay.
*Place:* DM2 "Spatial Partitioning", "Tree Partitioning"; WS 3, 3.1, 3.3 to 3.6.
*Without the field's words:* a worker needs the shared tree fine near its own work and coarse elsewhere; the
coarse top goes to everyone; a node's address can be computed from what it is about; a missing node is asked for
while other work goes on.
*For sessions, this needs:* an address for stored knowledge that can be computed from its subject, and a miss that
is seen: the walk knows it wants a node and that the node is not at hand.

**BH7. What the method gives up, and where another method is better.**
The answer is approximate by construction. Each use is one-sided (a node acts on a body, not the body on the
node), so equal and opposite forces are no longer exactly equal and the total momentum is not kept (DR). On either
side of certain borders in space a different approximation is used, so the forces jump there and the total energy
wobbles even with perfect time steps; DR judges that this has little if any effect on results. Where bodies are
spread nearly evenly, large pulls from all sides almost cancel, and a tree code has trouble because each large
pull must be very accurate for the remainder to be right; a grid method does that far, smooth part quickly, but
cannot resolve anything smaller than its cell. Hence the combined scheme: the question is split cleanly by scale,
the grid takes the far part, the tree the near part, the walk covers only a small region, and the far part is
refreshed less often than the near (SP 4.5; DR 3.5.4). A third method, fitting a few fixed shapes, serves only
systems near rest (DR 3.5.3). WS warns that every statement of how the cost grows depends on what is held fixed.
*Place:* SP 4.4.3, 4.5; DR 3.5.1 "Critique" and consideration 4, 3.5.2 to 3.5.4; WS 1.
*Without the field's words:* answers are approximate and slightly inconsistent between askers, and worst when the
true answer is a small remainder of large opposing contributions. The field's practice is to split a question by
scale, give each part to the method that suits it, and refresh the slow far part less often.
*For sessions, this needs:* tolerance for approximate answers, and a guard for the case where the answer turns on
a small difference between large parts.

## Against his wording

1. *"An internal node stores a summary: total mass and center."* Yes (BH2).
2. *"You open the node only when that summary's error is too big for the answer you need."* The method as first
   made does not look at error. It compares size over distance with a fixed angle, which limits each use relative
   to itself and leaves the worst case unbounded (BH4). The form he describes is the later, corrected one: the
   node carries extra numbers about its content, the tolerance is an absolute amount, and a critical distance is
   computed per node.
3. *"Internal pages carry an error-bounded aggregate."* The aggregate alone is not error-bounded. The bound needs
   (i) more stored numbers on how the content is spread, (ii) a known law of how a contribution falls with
   distance, and (iii) an answer that is a sum (BH1, BH4). A lookup of one particular record is not a sum.
4. *"Not a rule that you always chase pointers to the leaves."* Yes, and the texts add the two cases where the
   leaves must be reached anyway: near the asker (BH1), and wherever the remainder of large opposing parts is what
   is asked (BH7).

## What the texts do not give

- The original paper of 1986 and its author's guide, and the 1994 paper on the failure of the simple rule (no
  open copies); the failure is stated here by the same authors in WS 2.2 and by DR's footnote.
- Updating a tree as bodies move, against rebuilding it: no text teaches it (BH2).
- Individual time steps: named as an issue in SP and WS, not taught.
- The bound's formula (garbled in the extracted WS text).
