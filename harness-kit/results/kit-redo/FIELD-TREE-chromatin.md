# Chromatin: account for the redo round (reader of 2026-12-08, Fable, high)

In the field's own terms only; nothing carried over to software. No laboratory procedure is recorded: where a text
names how something is measured, only what the measurement counts is kept. The base is the round-2 field file
`research-tree/build/units/context-tree-2/FIELD-CHROMATIN.md` (CH1-CH14, with its finisher's section 6), read in
full before this was written, with its passages file. This account adds what two later reviews by the same two
authors hold and gives sizes and conditions for the round-2 mechanisms (lost items CH-3 and CH-R, the second in
part). The entries with exact places are in `SOURCES-INDEX-TREE-B.md`.

| short name | text | read here | entries |
|---|---|---|---|
| MD21 | Mirny and Dekker 2021, "Mechanisms of chromosome folding and nuclear organization: their interplay and open questions" (`tree/chromatin/mirny-dekker-2021`) | body whole | MD-1 to MD-13 |
| DM24 | Dekker and Mirny 2024, "The chromosome folding problem, and how cells solve it" (`tree/chromatin/dekker-mirny-2024`) | **two parts only**: "Four mechanisms for folding chromosomes" and "The physical state of chromosomes" with "Studies of chromosome mechanics"; about a third of the body | DK-1 to DK-7 |

**How each size below is known.** "read here" = read in MD21 or DM24 in this round, at the entry given. "round 2" =
a figure the round-2 file quotes from its own texts (2016 to 2019 reviews, course notes, textbook pages); not
opened again here. Both texts read here are reviews: every size is quoted by them from the work they cite, and
several are from simulation, which the entries say. A few exponents in DM24 have damaged decimal points in the text
layer and are marked in its entry.

## 1. Mechanisms, with law, sizes, dependencies and limits

**CR-A. Grouping by state (compartments): held by the closed material, fine-grained, unspecific.** Like stretches
meet like, along one chain and between chains. *Law:* microphase separation of a chain built of blocks of
different kinds; domain sizes follow the block sizes in the sequence (DK-1). The attraction is "mostly" between
closed (B) stretches, "weaker" between open ones, and does not need the tether to the nuclear edge (MD-2). *Sizes:*
squares of 0.1 to 2 Mb in the map; subcompartments down to "several kilobases"; pieces of 10 to 20 kb still stay
grouped, pieces under 6 kb come apart within tens of minutes, closed slower than open (DK-1); the pattern is lost
in under 15 min at division and comes back over 2 to 4 h (MD-2). More than two kinds exist and not every kind in
every cell type (MD-3, DK-1). *Cannot:* choose partners: "in each cell a different configuration", "limited
specificity in terms of which specific DNA sequences interact" (DK-2); be steered by barriers or given a direction
(MD-6).

**CR-B. Loop extrusion: a weak, fast, short-lived motor whose activity, not its loops, does the work.** A motor
reels the fibre into a growing loop until it falls off or is stopped by a barrier that works from one side only.
*Sizes:* 1 to 3 kb per second, also in living cells (DK-3; bacteria about 1 kb/s there, 25 to 50 kb/min in MD-5);
stopped by 0.1 to 1 pN; on the fibre 5 to 20 min; loops of 100 to 200 kb (inferred, never seen singly); about
half the chromatin is inside some loop at any moment; contact raised most below 3 Mb (MD-5, DK-3). *What a domain
is:* two to three times more contact inside than across the edge, produced by loops at "different positions ... in
different cells and at different times"; "a fixed loop does not increase contact frequency within a loop interior,
nor insulates" (MD-4, MD-5). The two ends of a "loop" seen in the map are together in about 10 % of cells at a
moment (MD-4); two barrier sites 0.5 Mb apart hold a stable contact "only about once per day" (DK-6); single
barriers are permeable (DK-3). *What it is for:* reliable contact along one chain, steerable and directional;
scanning a long stretch from a fixed point so that one place meets many candidates in turn (MD-6). *Limit:* needed
for response to a new signal, "dispensable for the maintenance" of most steady activity (MD-6). *Encounters between
motors:* block, pass, or unload (DK-3).

**CR-C. The two pull against each other, and the loser is the fine grain.** Without the motor the state grouping
is "stronger and finer" and follows the marks better; with it, regions are "more stretched", and short stretches
are washed out first; a longer-staying motor weakens the grouping further. The cause is the stirring by the
active process, not the loops (MD-7; simulation in agreement with removal experiments).

**CR-D. One mechanism, two regimes, switched by one setting.** Short time on the fibre: sparse transient loops,
an open chromosome in which state grouping can form. Long time on the fibre: dense stable consecutive loops, a
compact rod, loops not positioned at any reproducible place. Blocking the motor's release in a non-dividing cell
alone gives the compact threads; one cell type lowers the release factor on purpose to get larger loops for
contacts across 2.8 Mb (MD-11, MD-12, DK-3).

**CR-E. The base fold: a long-lived unmixed state in which what is near in sequence is near in space at every
scale.** Fibres cannot pass through each other; mixing is extremely slow, so each chromosome keeps its territory
and each chain a crumpled, unknotted, "space-filling" state below about 10 Mb (MD-9, DK-5). *Law:* contact
probability falls as s^(-a), a about 1 to 1.2 between 0.5 and 10 Mb (1.1 from 10 kb to 10 Mb with the motor
removed); spatial distance grows as s^v, v about 0.25 to 0.3; an unconstrained chain has a about 1.5 and v about
0.5 (DK-5). *Dynamics:* about 1 micron of movement in 24 h; a 0.5 Mb region samples its shapes in about 40 min, a 2
Mb region not in 40 min (DK-6). *Open:* the measured motion (exponent 0.5) does not fit this state (expected 0.2 to
0.4); whether the state has a use or is "a memory" of the state after division (DK-5, DK-6).

**CR-F. Where the closed material sits is a separate mechanism from whether it groups.** Tethering to the edge
places it; without tethering it groups in the centre and everything else works; position at the edge is not
inherited strictly from one cell cycle to the next (MD-8, DK-4). What tethering is for: "largely unknown".

**CR-G. Use changes the fold little.** Blocking transcription "has only minor effects" on compartments and
domains; locally, heavy use moves and stiffens a gene and the transcribing machinery is a barrier to the motor
(MD-10).

## 2. Round-2 mechanisms with their sizes and conditions

| round-2 | sizes | conditions | place and how known |
|---|---|---|---|
| CH1 base order gives locality; frequency of meeting is the currency | free chain: about 1 cell in 100 at 100 kb, 1 in 1,000 to 10,000 at 1 Mb; exponent near -1; forces reach 1-5 nm (round 2). Read here: P(s) ~ s^(-a), a about 1 to 1.2 over 0.5-10 Mb, 1.1 over 10 kb-10 Mb without the motor; 1.5 for an unconstrained chain; distance ~ s^v, v 0.25-0.3; a 0.5 Mb region samples its shapes in about 40 min, 2 Mb not in 40 min; about 1 micron in 24 h | holds below about 10 Mb; needs fibres that cannot pass through each other; contact within 100-200 nm is not yet a working interaction | round 2 (its CH1); read here DM24: DK-5, DK-6; MD21: MD-9 |
| CH2 two organisers, independent, pulling against each other | 92 % of loops between facing marks; about 6,000 fuel units a loop; 375-850 bp/s (round 2). Read here: 1-3 kb/s in living cells; stall force 0.1-1 pN; residence 5-20 min; loops 100-200 kb; about 50 % of chromatin in loops at any moment; state grouping held mostly by attraction among closed stretches; short state regions washed out first; the cause is stirring, not loops. **Standing changed since round 2:** extrusion "has been directly observed" (2021); "mostly confirmed" (2024) | loop size is inferred from the contact curve, never seen singly; speed in cells from two cited studies | round 2 (its CH2); read here MD21: MD-1, MD-2, MD-5, MD-7; DM24: DK-1, DK-3 |
| CH3 a border decides who acts on whom; removing all changes little at first | 75.9 % of mouse borders found in human; 2 genes, or 370 genes, changed on sudden loss (round 2). Read here: barriers are directional and single ones permeable; the machinery is "essential for transcriptional response to stimuli" and "dispensable for the maintenance" of most constitutive activity | | round 2 (its CH3); read here MD21: MD-5, MD-6; DM24: DK-3 |
| CH4 grouping only shifts odds; the map is an average | about two-fold inside against across; a loop cuts outside contacts by about 30 % (round 2). Read here: two- to three-fold; ends of a "loop" together in about 10 % of cells (within 200-300 nm); a stable contact between two barriers 0.5 Mb apart about once per day; a fixed loop would give neither the enrichment nor the insulation | microscopy on single cells; simulation for the last | round 2 (its CH4); read here MD21: MD-4, MD-5; DM24: DK-6 |
| CH5 what is seen depends on resolution and method | 1,300 against over 2,000 or 4,000 domains; 2 to 80 states tried (round 2). Read here: domains first seen at about 100 kb resolution, dots and stripes only at higher; two compartment types at megabase resolution became many subtypes "as small as several kilobases"; a third type and further exceptions; stripes up to 1-3 Mb | | round 2 (its CH5); read here MD21: MD-3, MD-4; DM24: DK-1 |
| CH6 a stable core and a part regrouped by state | 70 % of edge association constant, 30 % variable; 91 % and 67 % agreement between species (round 2). Read here: no new share; compartment type correlates with the sequence yet is set by state and differs by cell type; edge position of a stretch not strictly inherited between cell cycles; not every subcompartment kind in every cell type | | round 2 (its CH6); read here MD21: MD-2, MD-8; DM24: DK-1 |
| CH7 the inactive part is larger, denser, at the edge, groups with itself | 64 % of the genome in repressed states; edge domains 0.1-10 Mb (round 2). Read here: the closed-closed attraction is the main force of the whole grouping; closed pieces dissociate more slowly than open; at the edge only because tethered (the untethered default is the centre); the repeat-rich closed part is not visible in the map; more closing mark makes the fibre stiffer | | round 2 (its CH7); read here MD21: MD-2, MD-8; DM24: DK-1, DK-7 |
| CH8 open and closed is graded, marked, reversible, of several kinds | over 100 kinds of mark; four closed kinds (round 2). Read here: more compartment kinds than two, each with its own combination of marks; no size | | round 2 (its CH8); read here MD21: MD-3; DM24: DK-1 |
| CH9 how a region changes state | "less than a minute" after the mark for some changes; half of forcibly tethered regions silenced (round 2). Read here: **nothing**: neither text treats the change of state of a stretch; both list as open whether grouping is the result or the driver of activity and marks | | round 2 (its CH9); MD21: MD-13 for the open question |
| CH10 closed means not readable until opened | (round 2). Read here: "how do repressive compartments repress" is listed as not known (density, edge position, marks or recruited repressors) | | round 2 (its CH10); read here MD21: MD-13 |
| CH11 the contact map as a measurement | 10 million pairs for 1 Mb bins, 200-300 million for 40 kb, 5 billion for 5 kb (round 2). Read here: the map of median distances from microscopy resembles the contact map, with large cell-to-cell variation; contacts among active stretches are visible only by averaging thousands of places; closeness is not working contact (40 min to sample against once a day to hold) | | round 2 (its CH11); read here MD21: MD-4; DM24: DK-1, DK-6 |
| CH12 the map is largely predictable from one-dimensional tracks | 2.4 billion reads in 15 states (round 2). Read here: the compartment type is one number per stretch (first eigenvector); without the motor the grouping follows the marks more closely, so the one-dimensional prediction is best where extrusion is absent and worst for short stretches where it is active | | round 2 (its CH12); read here MD21: MD-2, MD-7 |
| CH13 the grouping follows use at least as much as it prepares it | (round 2). Read here: blocking transcription has "only minor effects" on the fold, so the fold does not simply follow use either; the question result-or-driver is still open in 2021 | | round 2 (its CH13); read here MD21: MD-10, MD-13 |
| CH14 over evolutionary time the base order is rearranged in domains | (round 2). Read here: nothing | | round 2 (its CH14) |

## 3. What changed against the round-2 file

- **The loop motor is no longer a hypothesis** (CH2's "standing in the texts"): watched extruding outside the cell
  by 2021, measured in living cells by 2024, with speed, force and residence time (CR-B).
- **A domain is not a loop.** Round 2's CH2 has "the loop's size is the motor's time on the fibre" and CH4 has the
  marks making "the cut fall at the same place every time". The later texts sharpen both: the enrichment inside a
  domain comes from many transient loops at different places, a fixed loop would not produce it, and the positioned
  contact between two marks exists in about a tenth of cells at a time (CR-B).
- **The blur of the state grouping is caused by the motor's activity**, and it falls first on short stretches
  (CR-C); round 2 had the competition without the cause or the size dependence.
- **The base fold has a name and a law** (CR-E): round 2's CH1 gave the exponent "near -1" as a description; the
  later text gives the state it belongs to, its range and what an unconstrained chain would show instead.

## 4. What the texts do not hold, and what is unread

Still not in any text read in either round: what opening or closing one stretch costs, and a rule for which
stretch is closed (CH9, lost item CH-R's first size); a fuel cost of extrusion beyond round 2's figure; a measured
gain in the speed or reliability of use from folding. Both texts say that what the fold is for is largely open.

Unread on disk for this field: about two thirds of `dekker-mirny-2024` (the opening; the combined action of the
mechanisms; interphase against division; across the tree of life; structure and function, with the roles of
folding in gene control; the immune-receptor locus; the outlook); `mirny-imakaev-abdennur-2019`;
`libretexts-bergtrom-8.04-genes-chromatin`; `libretexts-jakubowski-23.03-chromosome-packaging`;
`mit-6047-compiled` (chapter 22 text); `saarland-hic-v7`. Not had: a chapter of a standard cell-biology textbook
(the owner).
