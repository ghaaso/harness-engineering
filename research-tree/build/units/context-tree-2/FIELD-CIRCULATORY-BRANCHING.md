# Field file: the branching of the blood-vessel tree (second refuter, session 8a680352, 2026-12-02)

This file takes the place of the first refuter's stub, which held nothing from the texts. The stub's one caution
(the cube rule against equal cross-section, given there from prior knowledge) is confirmed at the source below,
under VB5 and "Against his wording".

**Read by me, in full** (texts under `research-tree/build/teaching/context-tree/vessels-*`; sources and sizes in
`FETCH-D.md`): Klabunde, *Cardiovascular Physiology Concepts*, nine hemodynamics pages of a teaching site ("KL h003"
= its page h003); West, Brown and Enquist 1997, the model of the whole tree ("WBE", with the journal's page numbers
122 to 126); Hagmeijer and Venner 2018, a critical review of the minimum-work theory of branching, sections I to V
("HV"); Baeyens and Schwartz 2016, a short tutorial review of how a vessel senses flow and remodels ("BS", by
section title). Every line of the four `text.txt` files was read. Two defects of the extracted text: WBE's file
opens with 21 lines from the end of another article (not this field; skipped), and its Greek letters and signs were
lost, so each exponent is read from the words around it (the text says in words which rule keeps the area and which
increases it), not from the garbled symbols. **Statements below are paraphrases with their place; one phrase is
quoted, in VB5.** Organising principles only; BS's molecular detail is left out.

**Scope test (rule 8).** The task needs from this field: what fixes the size of a branch; whether and why that
differs between the top and the bottom of the tree; how the whole tree follows; how a branch reaches its size with
no planner; and the limit of each. HV gives the first with its derivation and limits, WBE the second and third, BS
with HV IV.C the fourth, KL the physics under all of them and where the resistance sits. Together the scope equals
the task's. Passed, with the gaps listed at the end; nothing more was fetched.

His words: vessels "do not use one fanout from heart to capillary"; "each branch is sized so the daughters'
cross-section matches the parent, because the cost is drag at that level of the tree"; pick fanout "from the
bandwidth and latency of that tier of the memory hierarchy"; "the top of the tree and the leaves should not have
the same width".

## Mechanisms

**VB1. What it costs to pass a load through a tube is a known law, steep in the tube's size.**
Flow is the pressure difference divided by the resistance. A tube's resistance grows with its length and with the
fluid's thickness and falls with the fourth power of its radius: twice the diameter, one sixteenth of the
resistance. Flow is mean speed times cross-section, so at a fixed flow the speed goes as one over the radius
squared. The law holds for long straight tubes, a simple fluid and steady layered flow, and the page says that in
the body flow does not follow it exactly; in the aorta those conditions are not met (the flow pulses and is fast),
and pulsed flow adds to resistance. HV writes the general form: pressure drop = c · flow^a · radius^(-b) · length,
with a and b set by the kind of flow (1 and 4 for steady layered flow; 1.75 and 4.75, or 2 and 5, for the two
turbulent kinds). *Place:* KL h001, h003, h006, h013; HV II, table I.
*Without the field's words:* moving a load through a channel has a cost that is a known function of the load and of
the channel's size; the function's form depends on the regime of transport.
*For sessions, this needs:* a cost law for each tier: what one crossing costs as a function of how much is moved
and how large the unit is.

**VB2. Where the cost sits in the tree, and control sits where the cost is.**
The organs hang side by side off the aorta. Inside an organ the segments follow one another (small artery,
arterioles, capillaries, venules, vein), each segment being many vessels side by side. Costs in sequence add; side
by side they divide: a set of parallel vessels resists less than its least resistant member, which is why the
capillaries, each the most resistant vessel there is, make up a small part of the total. The page's worked model
gives the shares as 20, 50, 20, 6 and 4 of 100; small arteries and arterioles together are about 70 % of an organ's
resistance, and the large arteries about 1 %. Two consequences are drawn. A change counts in proportion to its
tier's share, and flow is regulated in the tier with the largest share: each organ sets its own flow by changing
the diameter of its small arteries and arterioles on local signals of need, while the system holds the supply
pressure in a narrow range. *The page's counterexample to reading VB1 alone:* halving the radius of a large artery
raises that artery's resistance sixteen-fold and the total by about 15 %, because the artery is 1 % of the total;
a large artery has to lose more than half its radius before flow suffers. WBE finds the same split for the whole
tree: the total resistance is dominated by the small vessels, the total volume of blood by the large ones.
*Place:* KL h001, h002, h004, h005; WBE p. 125.
*Without the field's words:* in a chain of tiers the total cost is the sum of the tiers; a tier of very many units
side by side can be cheap in sum though each unit is dear; an adjustment pays in proportion to its tier's share;
the cost of passing and the cost of holding sit at opposite ends of the tree.
*For sessions, this needs:* each tier's share of the total cost, known before choosing where to act.

**VB3. One branch is sized from two opposed costs (the minimum-work rule).**
The idea HV credits to Murray: count not only the power that pushes the flow but also the power that keeps the
fluid itself, which is proportional to the volume held. The first falls steeply as the tube widens, the second
rises with the radius squared. For steady layered flow the minimum lies where the radius cubed is proportional to
the flow, with the same constant for every tube of the network. Since flow is conserved at a junction, the parent's
radius cubed equals the sum of the daughters' cubes (two equal daughters: each 1/1.26 of the parent). At the
minimum the pushing power is half the holding power. HV's formula for a wrong radius x (as a multiple of the best)
is cost = (1/3)·x^-4 + (2/3)·x². *Arithmetic of mine on that formula:* 10 % too narrow or too wide costs under 5 %
more; half the best radius costs 5.5 times the minimum, double costs 2.7 times. So the optimum is flat nearby and
steep on the narrow side.
*Rests on:* a known flow through each channel; flow conserved at junctions; a holding cost proportional to volume;
steady flow.
*Cannot:* (a) The rule seen at a junction is necessary for the minimum and not sufficient. HV's counterexample:
daughters whose cubes are one third and two thirds of the parent's, carrying two thirds and one third of the flow,
satisfy the junction rule while no channel is at its optimum. The principle is the relation between each channel's
size and its own load; the junction rule is only its consequence, and HV says the literature often takes it for
the principle. (b) The exponent is not a constant: it is (b+2)/(a+1) from VB1's law, 3 for layered flow, about
2.45 and 2.33 for the two turbulent kinds. (c) It says nothing for pulsed flow (VB5).
*Place:* HV I; III (theorem 1, equations 36 to 40); IV (theorem 2, remark 2, B.a); V; tables II and III.
*Without the field's words:* size each channel from the load it carries, at the point where a cost that falls with
size meets a cost that rises with it; what is then seen at a junction follows, and does not by itself show that
anything is optimal.
*For sessions, this needs:* two costs of opposite slope in the size of the unit, both known, and the load per unit.

**VB4. The whole tree follows from three demands, and the number of daughters comes out the same at every level.**
WBE's three demands: the network must reach every part of the body's volume; its last branch, the capillary, is a
unit whose size does not change with the size of the body; and the energy spent on distribution is least. From
these the paper derives a self-similar tree: the same number of daughters per branch at every level, each level's
branches shorter than the last by a fixed ratio (from the demand to fill space, at every level), and radii by a
ratio that is fixed where the flow does not pulse. Depth grows with the logarithm of size: an animal ten million
times heavier has about 70 % more levels from aorta to capillary. The capillary's radius, length, speed and
pressure drop are the same in every animal; a larger body has more capillaries, each serving more tissue. The
paper stresses that such a network has to be treated whole and cannot be modelled by one or a few typical vessels,
because the sum over levels scales differently from any single tube; and that the results depend neither on the
number of daughters nor on most details of the branching. It calls itself an idealised first approximation (no
tapering, no turbulence, no effects at junctions) and notes that a change of body size means redesigning the whole
system. *Place:* WBE p. 122 to 123, 125 to 126.
*Without the field's words:* fix the terminal unit by what it has to do; require that every terminal unit be
reached; minimise the total cost. A tree with one branching number throughout follows, its depth the logarithm of
the number of terminal units.
*For sessions, this needs:* a terminal unit whose size is fixed by its own job and not by the size of the whole,
and a total cost that can be written as a sum over levels.

**VB5. Two sizing rules in one tree, with a step where the cost changes kind.**
In the large vessels the flow is a pulse wave. There the fluid's thickness plays almost no part, a tube's
opposition to the wave goes as one over the radius squared (not the fourth power), and least loss requires that the
daughters' total cross-section equal the parent's; the paper's reason is that the wave is then not reflected back
at a junction, the same as matching impedances where electrical lines join. In the small vessels the wave has died
out, thickness dominates, VB1's fourth-power law returns and with it VB3's cube rule, under which the total
cross-section grows at every branching. So the ratio of daughter to parent radius is not the same at every level:
figure 2 shows a step "from area-preserving pulse-wave flow in major vessels to area-increasing Poiseuille-type
flow in small vessels". The step lies where the two kinds of opposition are equal. The number of levels under the
viscous rule is the same whatever the body's size; a larger body adds levels at the top. For humans (three
daughters per branch, about 22 levels) the viscous rule competes after a few branchings and dominates after about
seven; in a three-gram shrew, just beyond the aorta. *Why neither rule serves alone, in the paper:* with equal
cross-section throughout, the blood would move at one speed from aorta to capillary, but it has to slow down for
exchange across the capillary wall; with the cube rule throughout, the scaling of the whole comes out wrong
(exponent 1 where 3/4 is observed). With both, the speed in the aorta is about 250 times that in a capillary,
whatever the body's size. *Place:* WBE p. 124 to 125, figure 2.
*Without the field's words:* one tree under two cost laws; which one governs a level depends on the size of the
channel there; the sizing rule changes at the level where the two costs are equal; the levels next to the terminal
units are a fixed number, set by what the terminal unit needs, and growth adds levels at the far end.
*For sessions, this needs:* knowing which cost governs which tier, and that one tier's rule is not the other's
rule rescaled.

**VB6. Each vessel finds and keeps its size by itself, from one local signal.**
The moving blood drags on the wall; the drag rises with speed and thickness and falls with diameter. A lasting
change of flow changes the drag, and the vessel changes its diameter until the drag is back at its earlier level:
inward when the drag is low, outward when it is high, stable at the set level. Need travels up the tree this way:
tissue that needs more relaxes its arterioles, flow rises, the drag in the arteries upstream rises, and they widen.
The set level differs by kind of vessel and matches that kind's own flow (lymph vessels sit about ten times lower
than blood vessels). HV supplies why a local rule can reach the global optimum: for layered flow, every channel at
minimum power has the same wall drag, so "hold my drag at the set level" is VB3's rule carried out by parts that
never see the tree. There are two speeds: muscle tone in the small arteries and arterioles, fast (KL h002), and
rebuilding of the wall, slow (BS).
*Cannot:* the identity of the local rule and the optimum holds for layered flow only, and HV shows it false for
turbulent flow. How a wall holds a set level is not known: BS says a single reading compared with a fixed value is
unlikely to be the mechanism and offers its own scheme as highly hypothetical. Where flow reverses or comes from
several directions, as at junctions, the signal misleads, and those are the places where vessel disease starts.
Size, pulsing and direction of flow are sensed apart.
*Place:* BS, "Sensing flow magnitude", legend of figure 1, "Sensing flow frequency", "Sensing flow direction";
HV IV.C and V; KL h002.
*Without the field's words:* every channel measures one quantity on itself which, under that tier's cost law, has
the same value in every rightly sized channel; it grows when the reading is above target and shrinks when below; a
change of need at the terminal units reaches the upper levels as a change of that reading; the target is set per
kind of channel.
*For sessions, this needs:* a local reading whose constancy is shown, from the tier's cost law, to be the optimum
(here shown for one regime and false for another), and a target per kind.

## Against his wording

1. *"Do not use one fanout."* In WBE's model the number of daughters per branch is the same at every level; that is
   a result of the minimisation, and the paper's results do not depend on that number. What changes along the tree
   is the size of a daughter relative to its parent. His point survives if "fanout" is read as "width", which is
   the word of his last sentence.
2. *"Daughters' cross-section matches the parent, because the cost is drag at that level."* The texts give two
   rules with two reasons. Equal cross-section holds in the large vessels, and its reason is that the pulse wave is
   not thrown back; drag plays almost no part there. Drag, weighed against the cost of holding the blood, governs
   the small vessels, and its rule is the cube rule, under which cross-section grows. His sentence joins the rule
   of the first to the reason of the second (VB3, VB5).
3. *"Pick it from the bandwidth and latency of that tier."* Supported in this form: each tier is sized from the
   cost that governs that tier (VB5). The field is sharper in three ways. A branch's size follows from the load
   through it, not from its level as such (VB3). The leaf is fixed first, by its job, and the rest is derived from
   it (VB4). The cost of holding and the cost of passing sit at opposite ends (VB2).
4. *"The top and the leaves should not have the same width."* Yes: by WBE's figure the aorta's radius is about ten
   thousand times a capillary's.

## What the texts do not give

- No table of the tiers (number, radius, total cross-section, speed and pressure at each); only the end-to-end
  ratios in WBE and the shares of resistance in KL.
- No measurements at real junctions; how closely real trees follow either rule is stated by WBE as agreement with
  data and is not shown here.
- The two original papers on minimum work (no open copy); their derivation is in HV.
- The local rule in equations; BS is a short review and marks its own scheme as hypothetical.
- The veins, and what it costs to build or rebuild a vessel.
