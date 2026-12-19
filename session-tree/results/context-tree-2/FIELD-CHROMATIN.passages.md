# Field file: how the genome is arranged in the nucleus (refuter b4b0f003, 2026-12-02)

**Read by me, at passages** (texts under `research-tree/build/teaching/context-tree/`; `FETCH-C.md`): Rowley and
Corces 2018, "Organizational principles of 3D genome architecture", from "Features of Chromatin Organization" to the
start of "CTCF Loop Domains can be Explained by Extrusion", and the two sections "CTCF loops versus Compartmental
Domains" ("RC"); Dekker and Mirny 2016, "The 3D genome as moderator of chromosomal communication", from "Short-range
character of molecular interactions" to the start of "3D genome as an active moderator" ("DM"); Szabo and others
2019, the section "TAD structure and dynamics" ("SZ"). **Not read:** the two short textbook pages (packing levels,
open against closed), the mechanism sections on extrusion, the rest. How a region is moved between the open and the
closed state was not read. Organising principles only.

His words: the logical order is the sequence, the physical order is the fold; regions used together are looped into
contact; closed chromatin is the cold tier; the co-access matrix is measurable; "cluster bytes by what is touched
together, not by primary-key order".

## Mechanisms

**CH1. Two things can act on each other only if they already meet; so the frequency of meeting is the currency.**
The forces are short-range: two loci attract "only if located closer than ~1-5 nm", so "formation of most genomic
interactions will rely on initially stochastic contacts". On a chain, neighbours along the sequence meet far more
often than distant loci: the text's figures for a free chain are about 1 in 100 cells at 100 kb apart, 1 in 1,000 to
10,000 at 1 Mb, and at 10 Mb no more often than loci on different chromosomes (about 1 in 100,000). Movement is
local, so "communications at a distance ... are strongly suppressed". *Place:* DM, "Short-range character",
"Polymeric nature", "Localized dynamics".
*What follows:* the sequence order already gives locality for free. Everything else in this field is correction on
top of it. *For sessions, this needs:* a base order in which most of what is used together is already adjacent.

**CH2. Two separate organisers work on top of the sequence, and they pull against each other.**
(a) *By state.* Stretches in the same state of activity associate with each other, also over long distances, through
the affinity of the proteins bound there (the text's model: two classes of many-handed proteins forming two
phases). The fit is close: the contact map can be predicted "accurately" from measures of activity alone. Such
domains can be as small as one active gene.
(b) *By loops.* A motor loads onto the fibre and reels it into a growing loop until it meets boundary marks set on
the sequence in a matching orientation (92 % of such loops lie between marks that face each other). Inside a loop
contacts go up; across an anchor they go down.
*They are independent and they compete:* without the boundary protein the loops vanish and the state domains stay;
without the motor the loops vanish and the state domains become *sharper*; if the motor is not released the loops
grow longer and the state domains weaken. *Place:* RC, "Compartmental Domains and Transcription", "Formation ...",
"CTCF Loop Domains ...", "CTCF loops versus Compartmental Domains in 3D organization" with figure 3.
*Without the field's words:* one grouping follows what is active now and is self-assembling; another is set by
fixed marks along the base order and mixes whatever lies between two marks; more of the second blurs the first.
*For sessions, this needs:* to keep apart grouping by current use and grouping by fixed borders, and to expect that
strengthening one weakens the other.

**CH3. A border decides who can act on whom, and a misplaced border does harm.**
"There is only limited specificity" between a control element and its gene; what decides is "co-location within the
same insulated chromosomal domain". Moving a border so that a set of control elements shared a domain with another
gene switched that gene on in the wrong tissue. Genes in one domain vary together. *Place:* DM, "The 3D genome as
censor". *Counterexample this gives:* clustering is not harmless; whatever is put together acts on each other.

**CH4. The grouping only shifts odds, and the map is an average.**
Inside a domain contacts are "about two-fold" more frequent than across its border; a loop cuts outside contacts by
about 30 %. "Such modest increase ... cannot significantly insulate"; the text supposes an amplifier downstream and
says the mechanism "remain[s] to be understood". The map is taken over many cells: its pattern "is likely a
combination of individual interaction patterns present in each cell", and a strong spot may mean every cell or a
stable contact in some. In single cells "some ... may simply not get a contact". *Place:* DM "The 3D genome as
censor"; RC "Formation of Compartmental Domains", "Features".
*For sessions, this needs:* a measured co-use matrix read as frequencies over many jobs, not as a rule for one.

**CH5. What structure is seen depends on the resolution of the measurement; the neat hierarchy was partly made by
coarse bins.** At 1 Mb bins the state compartments looked many megabases wide and seemed to contain the smaller
domains: "a hierarchical model". At 5 kb bins they turn out as small as single loci, and the text's alternative is
that chromosomes "are organized into similarly sized compartmental domains and CTCF loops", not levels inside
levels. *Place:* RC "Features of Chromatin Organization", figure 1.
*Counterexample this gives:* a tree read off a coarse co-use map can be an artefact of the binning.

**CH6. Stable small blocks, regrouped by state.** The loop domains are "to a large extent tissue invariant"; the
larger state compartments differ by cell type, following which genes are active. Loci under 1 Mb apart can find
each other within hours, at 100 kb within minutes, at 10 Mb not within a cell's cycle. *Place:* DM "3D Genome
Compartmentalization".

**CH7. The inactive part is packed dense, with the active at its edge.** Repressed regions "form discrete and
compacted domains ... with active chromatin domains located at their periphery". *Place:* SZ. This is all I read
on the cold tier.

## Against his wording

The texts support "used together are brought into contact" in two different ways (CH2), and they add three things
his sentence leaves out: the base order still does most of the work (CH1); grouping changes odds about two-fold
(CH4); and a wrong grouping has a price (CH3). "The co-access matrix is measurable": yes, as a population average
at a chosen resolution (CH4, CH5).
