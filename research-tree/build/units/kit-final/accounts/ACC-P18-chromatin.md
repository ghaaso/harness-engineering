# ACC-P18: chromatin, step 2 reading (reader P18, 10 December 2026)

Field: chromatin (how a very long thread is packed so that any place on it can still be reached). Existing account:
`research-tree/build/units/kit-redo/FIELD-TREE-chromatin.md` (CR-A to CR-G, and the round-2 rows CH1 to CH14). Where an
entry here is the same mechanism as one of those, it carries that name in its title and adds only what the account
lacks or has differently. In the field's own terms; nothing carried over; no laboratory procedure written (rule 6):
where a text describes how a measurement is made, only what it counts is kept. Every place is a line range of the plain
copy under `C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\tree\chromatin\<key>\`.

| id | key | lines in plain copy | lines read | entries |
|---|---|---|---|---|
| X-128 | mirny-imakaev-abdennur-2019 (`text.txt`) | 743 | 1-743 (body 53-311; references 313-743, read for the authors' notes on cited work) | P18-1 to P18-16 |
| X-126 | libretexts-jakubowski-23.03-chromosome-packaging (`text.txt`) | 809 | 1-809 (page body 244-685; 1-242 and 687-809 are site navigation, macros and references, read, no mechanism) | P18-17 to P18-27 |
| X-129 | mit-6047-compiled (`text-ch22-chromatin-interactions.txt`; chapter 22 only) | 464 | 1-464 | P18-28 to P18-36 |
| X-130 | saarland-hic-v7 (`text.txt`, speaker notes of 38 slides) | 404 | 1-404 | P18-37 to P18-46 |
| X-125 | libretexts-bergtrom-8.04-genes-chromatin (`text.txt`) | 352 | 1-352 (body 254-315) | P18-47 to P18-49 |

## X-128. Mirny, Imakaev, Abdennur 2019, "Two major mechanisms of chromosome organization" (review)

A short review (body lines 53-296) by the authors of the loop-extrusion model. Every size is quoted from cited work;
several mechanisms are from simulation, which the entries say.

## P18-1. The contact map is a population sum of single-cell contacts, a continuous signal (X-128 mirny-imakaev-abdennur-2019; CH11, CH4)
- What it is: each captured event records that "in one cell, a pair of genomic fragments containing those two loci were
  in sufficient spatial proximity"; contacts "are obtained in bulk from millions of cells to produce a contact
  frequency map". Unlike one-dimensional signal tracks, the map "cannot be reduced faithfully to a set of isolated
  peaks or features"; it is "a continuous signal with a variety of complex patterns occurring at different scales", and
  different processes make different patterns; perturbing a process and watching which class of pattern changes is how
  the processes are told apart.
- Law: none stated.
- Sizes: "millions of cells" per map (line 72).
- Conditions: "the strength of a peak in a Hi-C map does not indicate the temporal stability of the underlying
  interactions" (lines 120-121); the authors therefore use "loop" only for "a stretch of chromatin fiber with two ends
  in close proximity", never for a peak (lines 119-122). Pattern names ("domain", "compartment") are "suggestive terms
  that make it didactically difficult to differentiate pattern from interpretation" (lines 118-119).
- Cannot do: a map does not give the stability in time of a contact (lines 120-121).
- Depends on: none.
- Place: "The map and the territory", lines 65-75 and 118-122.

## P18-2. Two classes of pattern, told apart by range and by the off-diagonal checkerboard (X-128; CH5, CR-A, CR-B)
- What it is: (a) the checkerboard, "visible on Hi-C maps both within and between chromosomes", from active and inactive
  chromatin separating in space: higher contact between regions of the same type, lower between different types (A/B
  compartments; the intervals are called "compartmental domains" here). (b) cohesin-dependent patterns (TADs): regions
  with higher contact inside than with neighbours, edges often enriched as stripes, focal peaks at corners, apparent
  nesting and grids. The two differ: TADs show no off-diagonal checkerboard; "All cohesin-dependent patterns are local,
  i.e. formed by nearby (<3Mb) genomic regions", while the checkerboard "is a global pattern seen not only along the
  diagonal but far from the diagonal, both within chromosomes and between chromosomes".
- Law: none stated.
- Sizes: TADs "around 2–4-fold" more contact inside than between neighbouring TADs (line 104); cohesin-dependent
  patterns at "normally <3Mb" (line 94) and "<3Mb" (line 113).
- Conditions: the two are "very often conflated", "especially in lower resolution Hi-C maps, as both manifest square
  areas along the diagonal" (lines 110-111). "Though they were originally thought to be organized hierarchically", TADs
  and compartmental domains "span comparable length scales, overlap, and coexist throughout the genome in interphase"
  (lines 114-116). TAD patterns are "evident primarily in vertebrate maps" (line 103).
- Cannot do: none stated.
- Depends on: P18-1.
- Place: lines 77-116 (Figure 1 caption lines 83-101).

## P18-3. Loop extrusion with barriers (X-128; CR-B)
- What it is: "a loop-extruding factor binds the chromatin fiber and reels it in from both sides, thus extruding a
  progressively growing loop. Once the loop-extruding factor dissociates, the loop is left to diffusively fall apart."
  The process "when performed by multiple independently acting loop-extruding factors" reproduces domain formation and
  the compaction and segregation of chromatids (simulation). Certain DNA-bound proteins (CTCF; possibly YY1, Znf143)
  "stop or pause loop extruding complexes"; CTCF barriers are "directional": they impede complexes extruding towards
  them from one side but not from the other. "By interfering with loop extrusion, barrier-forming proteins can modulate
  the frequency at which different genomic elements are brought together."
- Law: none stated.
- Sizes: conjectured "since the 1990s", unexplored until 2012 (line 126).
- Conditions: the factors are cohesin and condensin (SMC family) by knockdown evidence (lines 129-130).
- Cannot do: none stated here (open questions in P18-8).
- Depends on: none.
- Place: "Loop extrusion in interphase", lines 126-134.

## P18-4. A domain is made by added contacts inside it, not by insulation; it needs turnover (X-128; CR-B "what a domain is")
- What it is: "TAD patterns arise not because loop extrusion prevents spontaneous spatial contacts between neighboring
  TADs, but because extruded loops mediate additional contacts within the regions that emerge as TADs." Every locus
  has a baseline contact frequency from the polymer; extrusion compacts locally and adds short-range contacts; a
  barrier "blocks these extrusion-mediated contacts from propagating to pairs of loci on opposite sides of it". The
  enrichment "cannot arise solely from two CTCF sites being tethered as a loop: it requires the continuous action and
  turnover of extruded loops mediating the additional contacts within the intervening DNA". Figure 2: without barriers
  extrusion adds short-range contact but "No extrusion-dependent domains are visible"; with barriers the added contacts
  are confined to intervals between barriers.
- Law: none stated.
- Sizes: none stated.
- Conditions: in single cells, both microscopy and single-cell maps show enrichment inside TADs "despite widespread
  'violations' of TAD borders in individual cells and 'clumpiness' of contacts (both with and without cohesin)"; the
  violations are the baseline contacts that extrusion does not prevent; the clumps are "the tendency of neighboring
  regions of a polymer to spontaneously cluster together", seen in simulation snapshots with and without extrusion
  (lines 281-286).
- Cannot do: extrusion "does little to prevent spatial contacts between neighboring TADs" (lines 141-142).
- Depends on: P18-3.
- Place: lines 136-153 (Figure 2 caption 148-153) and 281-286.

## P18-5. Directional, partly permeable barriers give stripes, corner peaks, grids and apparent nesting (X-128; CR-B, CH5)
- What it is: an extruder stopped at one barrier in one direction "can continue to track along the chromatin fiber in
  the other direction, connecting this site to downstream loci"; summed over cells this is a stripe from the barrier.
  Two near barrier sites meet more often "because both of them impede loop-extruding cohesins"; a corner peak is fed by
  "a single extruded loop or any succession of consecutive loops (rosette) connecting two barriers". Simulations with
  "directional and partially permeable barriers" reproduce stripes at edges, peaks at corners between convergently
  oriented sites, and grids of peaks. "the often-noted nested appearance of TADs in Hi-C maps arises without
  hierarchical spatial folding because extrusion barriers at CTCF-binding sites are both directional and vary in their
  degree of permeability".
- Law: none stated.
- Sizes: none stated.
- Conditions: permeability varies "due to do different numbers of binding sites, levels of CTCF occupancy, and rates of
  CTCF exchange" (line 162).
- Cannot do: none stated.
- Depends on: P18-3, P18-4.
- Place: lines 155-162.

## P18-6. What does not make a domain: three rejected mechanisms, each with its counterexample (X-128)
- What it is: (1) affinity between monomers of different types: affinities "also drive attracted domains together and
  unattracted domains apart", so they "necessarily generate an off-diagonal checkerboard" (a model of compartments, not
  of TADs), and they "cannot explain the experimentally observed fusion of neighboring TADs upon loss of CTCF or
  engineered deletion of CTCF sites". (2) CTCF-CTCF affinity: makes stable loops between borders, which "cannot lead to
  enrichment of contact frequency within TADs", and would raise contact between every pair of CTCF-bound loci "in all
  orientations, including pairs at large genomic distances and between chromosomes"; the data show no such enrichment
  beyond 3 Mb. (3) borders with different physical properties (rigidity, thickness): simulated, "failed to provide
  relative insulation of neighboring TADs at length-scales larger than the sizes of borders".
- Law: none stated.
- Sizes: "no such enrichment for pairs of CTCF sites separated by more than 3Mb" (line 170).
- Conditions: none stated.
- Cannot do: as above for each mechanism.
- Depends on: P18-4.
- Place: lines 164-172.

## P18-7. Extrusion: speeds, exchange time, what stops it, and why it cannot be seen directly in a single cell (X-128; CR-B)
- What it is: the model's predictions agree with removal of the barrier protein (globally or by site deletion) and with
  removal or enrichment of the motor; extrusion is "ATP-dependent and transcription-independent", though loading and
  unloading "could be coupled with transcription". Motor loss predicts and shows decompaction; barrier loss does not
  (Hi-C and microscopy). In bacteria, SMCs "zip two chromosomal arms together", giving direct sight of progressive
  extrusion. Single molecules: ATP-dependent translocation and extrusion on naked DNA; "can overcome nucleosomes but not
  CTCF while sliding". In living cells the anchor points of an extruding loop "are not special", so "neither
  single-cell Hi-C nor super-resolution microscopy can tell them apart from myriad other physical contacts or loops".
- Law: none stated.
- Sizes: bacterial speed "25–50 kb/min" (line 180), 50 kb/min in reference 51's note (line 546); in eukaryotes "SMCs
  exchange every 5–20 min and move at speeds ~10–50 kb/min" (line 182). Account CR-B gives 1-3 kb/s from the 2024 text;
  this 2019 text gives ~10-50 kb/min (about 0.17-0.8 kb/s).
- Conditions: convergent transcription slows bacterial extrusion (reference 52 note, lines 550-551).
- Cannot do: extrusion in vivo not directly observed in eukaryotes as of 2019: "a daunting challenge" (lines 182-184).
- Depends on: P18-3.
- Place: lines 174-184; reference notes lines 545-551.

## P18-8. Compaction by extrusion needs two-sided reeling; open questions of the mechanism (X-128)
- What it is: the molecular mechanism "is unknown". Open: whether extrusion goes in both directions from the loading
  site (as the models assume) or one side only (as seen in vitro for yeast condensin). A theoretical study "suggested
  that effective chromosome compaction (e.g. ~1000-fold for vertebrate chromosomes) requires two-sided extrusion".
  Further open: how CTCF holds cohesin "in spite of the relatively rapid turnover of CTCF on DNA"; targeted loading and
  unloading; interaction with transcription.
- Law: none stated (the requirement is stated as a result of reference 58, a 2018 preprint, "Limits of chromosome
  compaction by loop-extruding motors").
- Sizes: "~1000-fold" compaction (line 188).
- Conditions: holds for the cited theory; one-sided extrusion seen only for yeast condensin in vitro (line 187).
- Cannot do: none stated.
- Depends on: P18-3.
- Place: lines 186-191.

## P18-9. Division-time packing: a gapless array of consecutive loops, then nested loops, on a scaffold (X-128; CR-D)
- What it is: "exchanging loop-extruding factors can fold a chromosome into a gapless array of consecutive loops,
  achieving ~1000-fold lengthwise compaction" (theory and simulation). In 3D the array is a "bottle-brush", loops
  emanating from a central scaffold of extruders; consistent with maps of mitotic chromosomes. With topoisomerase II
  activity, extrusion "leads to segregation and disentanglement of sister chromatids". Time-resolved maps through
  prophase and prometaphase: compaction explained by "progressive enlargement of consecutive loops and the formation of
  nested loops"; condensin II for consecutive, condensin I for nested loops. In interphase the same kind of process by
  cohesin gives "a sparse dynamic array of loops", with barriers (Figure 3).
- Law: none stated.
- Sizes: "~1000-fold lengthwise compaction" (line 196). Reference 61's note: loops "get progressively larger through
  prophase"; compartments and TADs are lost during the process; the scaffold is a spiral (lines 589-591).
- Conditions: the disentanglement needs topoisomerase II activity alongside extrusion (line 197-198).
- Cannot do: none stated.
- Depends on: P18-3, P18-8.
- Place: "Loop extrusion for chromosome compaction and gene regulation", lines 195-209; reference note lines 589-591.

## P18-10. What extrusion is for: response to a new signal, not steady activity (X-128; CR-B "what it is for", CH3)
- What it is: removing cohesin and CTCF "showed limited effects on steady-state transcription"; cohesin "is necessary
  for the expression of inducible genes and the activation of inducible enhancers" after inflammatory stimuli; reduced
  cohesin promotes self-renewal and impairs differentiation; in the protocadherin cluster the cohesin-CTCF system
  serves enhancer-promoter communication for a combinatorial surface code. "cohesin-dependent loop extrusion may play a
  critical role in cellular decision making ... while possibly having a limited impact on steady-state transcription."
- Law: none stated.
- Sizes: none stated.
- Conditions: stated as suggested by the results, with "Future studies" needed (lines 215-217).
- Cannot do: none stated.
- Depends on: P18-3.
- Place: lines 211-217.

## P18-11. Grouping by state is microphase separation of a block copolymer; borders set by the interior state (X-128; CR-A)
- What it is: the checkerboard extends "throughout each chromosome but between all chromosomes as well".
  "compartmental domains appear to be defined by the chromatin state of their interior and never exhibit a nested
  appearance in the absence of TADs" (unlike TADs, which have sharp border elements). Cohesin/CTCF are ruled out as
  drivers: cohesin removal "leads to enhanced compartmentalization", CTCF removal "leaves them unperturbed". Histone
  marks and transcriptional state predict the compartment segmentation in fly and mammals. Physics: "reminiscent of
  microphase separation in polymers with two (or more) types of monomers"; "Even weak attraction between monomers of
  the same type is sufficient to drive phase separation in polymer systems." A proposed positive feedback between
  "spatial coalescence of like chromatin and genomic bookmarks can sustain the memory of epigenetic domains across cell
  divisions".
- Law: none stated beyond the qualitative rule quoted (weak like-like attraction suffices).
- Sizes: none stated.
- Conditions: the relation among compartments, expression, marks and recruited factors "remain to be disentangled"
  (lines 229-230); the memory feedback is "proposed" (line 230).
- Cannot do: the molecular players "are not yet known" (line 227).
- Depends on: none.
- Place: "Compartmental segregation by phase separation", lines 221-234.

## P18-12. Closed-closed attraction groups; the tether to the edge only places (X-128; CR-F)
- What it is: cells lacking parts of the lamina (progeria cells, "inverted nuclei") show that "heterochromatin-lamina
  interactions are dispensable for compartmental segregation". On loss of lamina interaction, heterochromatin moves to
  the centre and euchromatin to the periphery: "affinity of heterochromatic regions for one another is the primary
  driver of compartmentalization, while interactions with the lamina are important for the peripheral positioning of
  heterochromatin". Reference 76's note: modelling showed lamina-heterochromatin and euchromatin-euchromatin attraction
  "dispensable for establishing compartments", lamina attraction "necessary for localization of the heterochromatin
  compartment to the nuclear periphery".
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P18-11.
- Place: lines 234-240; reference note lines 653-655.

## P18-13. Grouping by state is slow, and in fast-dividing cells is partly fixed by where things start after division (X-128)
- What it is: "The processes of compartmentalization, however, are very slow as they involve all nuclear chromatin,
  and, in rapidly dividing cells, some aspects of this global organization can be in part determined by the initial
  positions of chromosomes, nucleoli and their interactions with the lamina upon exit from mitosis."
- Law: none stated.
- Sizes: none stated (account CR-A has: lost in under 15 min at division, back over 2 to 4 h, from MD21).
- Conditions: "rapidly dividing cells" (line 241).
- Cannot do: none stated.
- Depends on: P18-11, P18-12.
- Place: lines 240-242.

## P18-14. The motor's activity blurs state grouping, most for stretches under 100 kb, whatever the barriers (X-128; CR-C)
- What it is: with chromatin-bound cohesin depleted, "(a) compartmentalization patterns gets stronger and (b) shorter
  compartmental domains become more prominent"; more cohesin activity (release factor Wapl removed) "leads to weakened
  compartmentalization signal". Simulations: "a general polymer physics phenomenon where the active process of loop
  extrusion (irrespective of extrusion barriers) antagonizes the proper phase separation of a block copolymer"; it
  "weakens global compartmentalization by locally mixing compartmental domains of different type".
- Law: none stated.
- Sizes: "a particularly strong impact on short (<100Kb) euchromatic or heterochromatin regions" (line 250).
- Conditions: holds "irrespective of extrusion barriers" (line 249).
- Cannot do: "the influence of epigenetic state on loop extrusion dynamics remains to be uncovered" (line 251).
- Depends on: P18-3, P18-11.
- Place: lines 244-251.

## P18-15. Further folding mechanisms: pairing, transcription as a moving barrier, specific affinities above the baseline (X-128)
- What it is: pairing of homologous chromosomes (fly embryos, cell lines) gives patterns "likely formed by another
  mechanism"; pairing of sister chromatids is driven by cohesin "possibly through a non-extrusion mechanism".
  Transcription can pause extrusion or relocate cohesin; "loop extrusion slows down at highly transcribed rRNA genes"
  in bacteria (reference 59: "RNA polymerases as moving barriers"). Affinity between specific elements "is emerging as
  an independent mechanism", detected as "an enrichment of observed contact frequency over the baseline established by
  the compartmentalization and extrusion-mediated patterns": highly transcribed exon-rich genes (splicing factories),
  olfactory receptor genes in cis and trans, polycomb-silenced loci clustering within euchromatin.
- Law: none stated (the detection rule: observed above the baseline of the two major mechanisms, lines 262-263).
- Sizes: none stated.
- Conditions: whether super-enhancers and targets have such affinity "remains to be seen" (lines 266-267).
- Cannot do: none stated.
- Depends on: P18-3, P18-11.
- Place: "Other emerging mechanisms", lines 253-267.

## P18-16. Distance by microscopy and contact by Hi-C agree; contact falls as median distance grows (X-128; CH11)
- What it is: Hi-C records events of proximity; microscopy measures "the whole distribution of distances between loci,
  potentially providing more information". Contact frequency "is strongly anticorrelated with the median distance
  between loci"; compartments appear as smaller distances within a type than across; TADs as smaller distances within
  than across; cohesin loss removes TADs and raises distances inside them, "directly demonstrating the role of cohesin
  in local compaction".
- Law: none stated: "the nature of the observed relationship between the two remains unknown" (line 276).
- Sizes: tiling of "1–5MB regions" traced "with a resolution of 30kb" (lines 272-273).
- Conditions: none stated.
- Cannot do: the functional form linking contact and distance is not known (line 276).
- Depends on: P18-1, P18-4.
- Place: "Hi-C and microscopy", lines 269-286.

## X-126. Jakubowski and Flatt, Fundamentals of Biochemistry, 23.3 "Chromosome Packaging" (LibreTexts textbook page)

The plain copy holds site navigation (lines 1-242), the page body (244-685) and references and site matter (687-808).
The "Learning Goals" (lines 244-284) and the "Summary" (lines 653-685) are marked on the page as "written by Claude,
Sonnet 4.6, Anthropic" (lines 246, 655); figures quoted from them are marked so below. The topoisomerase and telomere
parts are kept only at the level of what each mechanism does to the thread; enzyme chemistry and structure details
(bond types, residues, structure files, lines 372-470 in part) are not written. Not written as a mechanism: the
mitochondrial genome note (16,569 base pairs encoding 13 proteins; about 1500 mitochondrial protein types coded in the
nucleus; lines 475-483).

## P18-17. The packing problem: length against the space it must fit (X-126 libretexts-jakubowski-23.03-chromosome-packaging)
- What it is: "A cell's genome is often much larger than the cell itself"; eukaryotes solve it "through a combination of
  supercoiling and packaging DNA around histone proteins"; prokaryotes, mostly without histones, "compress their DNA
  using nucleoid-associated proteins (NAPs) and supercoiling". The packing proteins "condense the DNA molecule to
  prevent it from becoming an unmanageable tangle", and "guide interactions between DNA and other proteins, helping to
  control which parts of DNA are transcribed". The summary states the double demand: packed "while keeping it
  accessible for replication, transcription, and repair".
- Law: none stated.
- Sizes: DNA of a human cell with 46 chromosomes stretched out "more than 6 feet (2 meters)" (line 303); unwound, "a
  length-to-width ratio of more than 10 million to 1 in human DNA" (lines 491-492); "approximately 1.8 meters of DNA"
  per diploid cell, "when wound around histones, the chromatin in the diploid cell is about 90 micrometers (0.09 mm)"
  (lines 492-493); nucleus "only a few micrometers in diameter" (line 657, summary, LLM-written).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P18-18, P18-21.
- Place: "Introduction" lines 291-306; "Histones and DNA packing" lines 487-493; summary 657-658.

## P18-18. Supercoiling: strain stored as twist and writhe; a long thread's middle behaves as if its ends were held (X-126)
- What it is: supercoiling is "the over- or under-winding of a DNA strand and is an expression of the strain on that
  strand"; it serves compaction and "regulation of access to the genetic code". A twisted segment closed into a circle
  contorts (a figure-eight is the simplest supercoil); "twist and writhe are interconvertible". "Because chromosomes can
  be very large, middle segments may act as if their ends are anchored. As a result, they may be unable to distribute
  excess twist to the rest of the chromosome or to absorb twist to recover from underwinding". Positive supercoiling
  (overwound) "is transiently generated during DNA replication and transcription, and, if not promptly relaxed,
  inhibits (regulates) these processes"; "most organisms' DNA is negatively supercoiled"; "Negative supercoiling
  enhances transcription, while positive supercoiling inhibits it". Supercoiled circles take a plectoneme or a toroid
  shape or a hybrid; "Plectonemes are more common in nature".
- Law: "Supercoiling can be represented mathematically by the sum of twist and writhe" (lines 326-327); twist = number
  of helical turns, writhe = number of times the double helix crosses over itself (lines 327-328). Written as "Lk = Tw
  + Wr (linking number = twist + writhe)" only in the LLM-written learning goals and summary (lines 250, 660).
- Sizes: relaxed B-DNA turns "once every 10.4-10.5 base pairs" (line 314); "For each additional helical twist being
  accommodated, the lobes will show one more rotation about their axis" (lines 323-324).
- Conditions: the anchored-ends behaviour holds for "very large" chromosomes (line 338).
- Cannot do: none stated.
- Depends on: none.
- Place: "Supercoiling", lines 308-348; line 359-360.

## P18-19. Copying and reading make strain and tangles ahead and behind the moving machine (X-126)
- What it is: "During DNA replication, strand separation leads to positive supercoiling ahead of the advancing protein
  machinery and to the formation of precatenanes behind"; precatenanes, "if not removed before replication completes,
  ... form catenated DNA molecules"; during transcription, positive supercoiling ahead and negative behind; knotting
  "can also occur as a result of DNA replication". With the untangling enzymes inhibited, bacterial chromosomes "undergo
  catenation and knotting" (catenation: two circles linked like chain links; knotting: interlooping within one
  circle). "In vivo, topoisomerase enzymes are crucial for preventing knots and catenanes from disrupting DNA
  structure."
- Law: none stated.
- Sizes: none stated.
- Conditions: tangles persist "if not removed before replication completes" (line 368).
- Cannot do: none stated.
- Depends on: P18-18.
- Place: lines 331-336; Figure 5 caption (A) lines 367-370.

## P18-20. Untangling by cutting, passing and resealing: one-strand and two-strand topoisomerases (X-126)
- What it is: topoisomerases "work by inducing transient DNA strand breaks, then unwinding and religating"; "if it's
  too hard, you cut through the impediment to unknot it". Type I "cut one of the two strands. Keeping that spot in
  place, the helix can spin to reduce strain", then the nick is repaired; it "unwinds new DNA and allows chromosomes to
  condense", relaxes the supercoiling made by polymerases, and acts at promoters. Type II makes "a double-stranded
  cut", passes another double-stranded segment (the transport segment) through the break in the gate segment, and
  reseals; in eukaryotes "they help sister chromosomes separate if they get tangled during cell division"
  (decatenation, resolution of knots). After a cycle a type II enzyme "either remains bound to the G-segment, ready to
  capture a consecutive T-segment, or ... dissociates"; for type IA, "Processivity requires that, after one relaxation
  event, the protein continue to another relaxation cycle without releasing the DNA". Many topoisomerases "sense
  supercoiling and either generate or dissipate it".
- Law: type IA re-ligation changes "the linking number by 1" per cycle (line 415); learning goals (LLM-written): "change
  linking number by ±1 per cycle (relaxing only negative supercoils, requiring ssDNA)", type IB relaxes "both positive
  and negative supercoils" (lines 254-256).
- Sizes: none beyond the step of 1 per cycle.
- Conditions: type II strand passage is ATP-dependent (lines 440, 455; learning goals line 257); type IA needs
  single-stranded DNA and relaxes only negative supercoils (lines 255, 663-664, LLM-written; figure 5(C) marks ATP or
  ssDNA requirement, line 378). Type IIB "lack a C-gate, so once the T-segment passes ... it is released" (line 456).
- Cannot do: "The sequence of steps and intermediates is hypothetical, and the cycle likely involves additional
  states" (line 400).
- Depends on: P18-18, P18-19.
- Place: "Topoisomerases" lines 350-378; "Topoisomerase I" 380-431; "Class II topoisomerases" 433-470.

## P18-21. The nucleosome: a spool every ~200 bp that binds any sequence (X-126; CH1 base level)
- What it is: four core histone kinds form an octamer; DNA wraps it; the linker histone H1 "binds the nucleosome at the
  entry and exit sites of the DNA, thus locking the DNA into place and allowing the formation of a higher-order
  structure". The most basic form is the 10 nm "bead-on-a-string" fibre. Binding is by many discrete contacts:
  "the ubiquitous distribution of nucleosomes along genomes requires them to be non-sequence-specific DNA-binding
  factors. Although nucleosomes tend to prefer certain DNA sequences over others, they can bind to virtually any
  sequence, likely due to the flexibility of the water-mediated interactions". The binding distorts the DNA: bent
  non-uniformly, with twist defects.
- Law: none stated.
- Sizes: octamer core "approximately 63 Angstroms in diameter"; "Around 146 base pairs (bp) of DNA wrap around this
  core particle 1.65 times" giving a particle "around 100 Angstroms across" (lines 498-499); "approximately 50 base
  pairs of DNA separating each pair of nucleosomes" (line 506); "over 120 direct protein-DNA interactions and several
  hundred water-mediated ones" (line 513); arginine in the minor groove "at all 14 sites" facing the octamer (line 518);
  twist 10.5 bp per turn free, 10.2 nucleosomal, "varying from 9.4 to 10.9 bp per turn" (line 520); nucleosome core 11
  nm (Figure 16, line 541).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: "Histones and DNA packing", lines 485-520; Figure 16 caption lines 541-543.

## P18-22. Histone tails reach out from the spool and link spools; their marks change the higher fold (X-126; CH8)
- What it is: tails are flexible and "largely unstructured"; the H3 and H2B tails pass between the DNA strands,
  "protruding from the DNA every 20 bp"; a basic stretch of the H4 tail binds an acidic surface of a neighbouring
  nucleosome, "potentially relevant for the higher-order structure", "suggesting that H4 tail acetylation distorts
  higher-order chromatin structure". The LLM-written summary adds that tails "are subject to extensive post-translational
  modifications that regulate chromatin accessibility and gene expression" (lines 672-673).
- Law: none stated.
- Sizes: tails "up to 30% of histone mass" (line 522); H4 basic region residues "16-25" (line 524); every 20 bp (line
  523).
- Conditions: the inter-nucleosome contact "is thought to occur under physiological conditions" (line 525).
- Cannot do: tails "are not visible in nucleosome crystal structures" (line 522).
- Depends on: P18-21.
- Place: lines 522-526; summary 672-673.

## P18-23. Levels of packing from 2 nm to the territory; the 30 nm fibre unconfirmed in cells (X-126; CR-E)
- What it is: "The formation of the DNA double helix represents the first level of chromosome packaging. Nucleosome
  formation represents the second level". In vitro, nucleosomes form a solenoid ("6 nucleosomes linked together by the
  Histone H1 linker proteins") or a zigzag, both about 30 nm, "proposed to form chromosome loops ... during cellular
  interphase and more condensed chromosome territories ... during mitosis". "The solenoid and zigzag structures reported
  in in vitro data have not yet been confirmed in vivo"; polymer models are "alternatives to the traditional 30 nm
  chromatin fiber, which recent studies have called into question". Each interphase chromosome occupies "a spatially
  limited, roughly elliptical domain known as a chromosome territory"; a territory "is composed of higher-order
  chromatin units, approximately 1 Mb in size. These units likely contain smaller loop domains ... Conversely, 1 Mb
  domains can also serve as smaller units within higher-order chromatin structures."
- Law: none stated.
- Sizes: double helix "approximately 2 nm", nucleosome core "approximately 11 nm", solenoid/zigzag "approximately 30
  nm" (lines 541-542); higher-order units "approximately 1 Mb" (line 546).
- Conditions: the 30 nm level from in vitro data only (lines 536-539).
- Cannot do: none stated.
- Depends on: P18-21.
- Place: lines 536-547; line 599.

## P18-24. Territories placed by gene density; a gene switched on can move inward on a decondensed loop (X-126; CR-F, CH7)
- What it is: "Chromosome territories are arranged radially around the nucleus. This arrangement is both cell- and
  tissue-type-specific and evolutionarily conserved"; "the gene-rich chromosomes occupy interior positions, whereas
  larger, gene-poor chromosomes tend to be located around the periphery". Territories "are also dynamic structures,
  with genes able to relocate from the periphery towards the interior once they have been 'switched on'. In other cases,
  genes may move in the opposite direction or remain in place. Evicting genes from their chromosome territories into the
  interchromatin compartment or a neighboring chromosome territory is often accompanied by the formation of large
  decondensed chromatin loops."
- Law: radial position "correlates with gene density and size" (line 550).
- Sizes: none stated.
- Conditions: some genes move the other way or not at all (lines 551-552).
- Cannot do: none stated.
- Depends on: P18-23.
- Place: lines 549-553.

## P18-25. A thin open layer at the territory surface where the work is done (CT-IC model) (X-126)
- What it is: in the chromosome territory-interchromatin compartment model, territories and an interchromatin
  compartment (space between them) are the two principal compartments. Within a territory "the inner part ...
  comprises more condensed chromatin domains", while "a thin (<200 nm) layer of more decondensed chromatin, known as
  the perichromatin region, lies around the chromosomal periphery. Functionally, the perichromatin region is the major
  transcriptional compartment and the site of most co-transcriptional RNA splicing. DNA replication and DNA repair also
  occur predominantly within the perichromatin region." Splicing factors come from the interchromatin compartment.
- Law: none stated.
- Sizes: layer "<200 nm" (line 571).
- Conditions: a model; see P18-26 for the competing ones and the lack of evidence.
- Cannot do: the lattice model reports transcription also "within the inner, more condensed chromosome territories"
  (line 576).
- Depends on: P18-23.
- Place: lines 562-574.

## P18-26. Competing models of how territories meet: channels, meshwork, uniform intermingling, shared factories, polymer ensembles (X-126)
- What it is: (lattice) chromatin "organized as an array of deoxyribonucleoprotein fibers of 10-30 nm in diameter",
  forming "a loose meshwork throughout the nucleus that intermingled at the periphery of chromosome territories", so
  inter- and intra-chromosomal spaces "are essentially contiguous". (ICN) intermingling fibres and loops make cis and
  trans contacts; "This intermingling is uniform"; it "allows high chromatin dynamics and diffusion-like movements";
  "ongoing transcription influences the degree of intermingling ... by stabilizing associations between particular
  loci", so interactions are "cell-type specific". Mapped intermingling regions "harbor a higher density of active
  genes"; fully differentiated cells showed "greater RNAPII enrichment" there than undifferentiated ones. (Fraser and
  Bickmore) "giant chromatin loops, which originate from chromosome territories and expand across the nuclear space to
  share transcription factories"; loops in cis and trans "can be co-expressed and co-regulated by the same
  transcription factory". (Polymer models) "assume a broad range of chromatin loop sizes and predict the observed
  distances ... as well as the probabilities of contacts"; they "emphasize the significance of entropy" and use
  "conformational chromatin ensembles based on three possible homopolymer states".
- Law: none stated.
- Sizes: fibres 10-30 nm (line 578).
- Conditions: "Given the lack of experimental evidence supporting these models, ... they only hypothesize the
  structural and chemical properties of intermediate chromatin structures" (lines 601-602).
- Cannot do: "the mechanisms that control the rate and extent of chromatin movement remain undefined" (line 602).
- Depends on: P18-23, P18-25.
- Place: "Models describing chromosome territory arrangement", lines 555-602.

## P18-27. End loss on every copy, buffered by expendable repeats; a count that limits divisions (X-126)
- What it is: copying runs one way, so the lagging strand is made in short pieces each started by a primer; "At the end
  of the lagging strand, it is impossible to attach an RNA primer, meaning a small amount of DNA is lost each time the
  cell divides". Telomeres, repeats at the ends, take the loss: "Each time a cell divides, a small section of telomeric
  sequences is lost ..., thereby protecting genetic information". Caps also "prevent the cell's DNA repair systems from
  treating them as damage". When "critically short", the cell enters senescence (no further division) or apoptosis:
  "Telomeres underlie the Hayflick limit, which represents the maximum number of times a cell can divide". Restoration:
  telomerase extends them in regularly dividing cells (stem cells, lymphocytes); the ALT pathway swaps telomeres by
  recombination, so "one set of daughter cells will have shorter telomeres, and the other set will have longer".
  Unbounded extension permits uncontrolled division (most cancer cells: high telomerase or ALT); short telomeres risk
  "improper chromosome recombination, ... genetic instability and aneuploidy". End structures: G-quadruplexes and
  T-loops with a D-loop stabilise and cap ends.
- Law: a fixed loss per division against a finite buffer, ending at a limit (lines 629-634); stated in words only.
- Sizes: lagging-strand pieces "about 100-200 nucleotides" (line 628); "300-8000 repeats" of TTAGGG in human telomeres
  (line 614), "several thousand repeats" (line 608), "hundreds to thousands of times" (line 632).
- Conditions: telomerase active only in some cell kinds (line 636).
- Cannot do: none stated.
- Depends on: none.
- Place: "Telomere Structures", lines 604-651.

## X-129. MIT 6.047/6.878 compiled notes (Fall 2015), chapter 22 "Chromatin Interactions" (Canas, Dasari; lecture 30)

Student-written lecture notes. The folder holds chapter 22 only, with the bench-method sections cut out (row note); the
plain copy is in a legacy encoding, a few symbols show as replacement marks (formulas at lines 275 and 278 lost their
multiplication signs). Sections 22.9 to 22.11 are headings only (lines 457-459). Where the notes describe measurement
methods, only what the measurement counts is kept.

## P18-28. The packing problem: further sizes (X-129 mit-6047-compiled; same mechanism as P18-17)
- What it is: local compaction by nucleosomes, global compaction as chromosomes at division. "While local organization
  (nucleosome packaging) and global organization (chromosome condensation) of DNA are somehow understood, the
  intermediate structures of DNA are not yet well characterized - many speculated states have only been observed in
  vitro"; the 3D conformation of "a certain chromosomal region containing several genes, is also largely unknown".
  "genes that are encoded in spatially neighboring regions are likely to be co-regulated."
- Law: none stated.
- Sizes: nucleosome "about 147 bps packed in 1.67 lef-handed superhelical turns" (lines 47-48; X-126 gives 146 bp and
  1.65 turns); packing "the equivalent of wrapping 20 km of 20 μm thick thread in something the size of a tennis ball"
  (lines 86-87).
- Conditions: none stated.
- Cannot do: "we do not have a complete mechanistic understanding" (lines 78-79); how location is maintained over the
  cell cycle is unknown (lines 71-73).
- Depends on: none.
- Place: 22.1.1 to 22.1.3, lines 45-88.

## P18-29. Territories: each chromosome in its own region, with radial preference, even when not condensed (X-129; CR-E)
- What it is: "some chromosomes have radial preferences within the cell nucleus, even when the cell is not actively
  undergoing division and the chromosomes are not condensed"; "The territories of homologous chromosomes usually do not
  lie ... near one another"; an "overarching nuclear 'architecture' ... conserved even between different cell types".
  The contact map confirms territories: "there were far more intra-chromosomal rather than inter-chromosomal
  interactions".
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: "it is unknown how that location is maintained and how different chromosomes continue to interact over the
  couse of the entire cell cycle" (lines 71-73).
- Depends on: none.
- Place: lines 49-55, 124-127, 239-240.

## P18-30. Domains held at the edge (LADs): large, gene-poor, quiet, with sharp marked borders (X-129; CH7, CR-F)
- What it is: the nuclear lamina, a protein meshwork on the inner nuclear membrane, organises chromatin "by directly
  interacting and binding with it". Lamina-associated domains are "characterized by low gene density and gene expression
  levels" (line 192; line 104 says "closely related to both high gene expression and low gene density", which the notes
  call "an interesting combination"). "the LAD boundaries are very sharply defined"; aligned starts show borders
  "particularly marked by CpG islands, outward pointing promoters, and CTCF binding sites". On why CTCF: "Perhaps they
  help maintain LADs. They could perhaps prevent the LADs from 'spreading'" (FAQ). Polycomb repression "works on a
  smaller scale than LAD. It occurs outside of LADs, as an additional repression mechanism".
- Law: none stated.
- Sizes: "Approximately 1300 LADs" in human fibroblasts, "ranging from about 0.1Mb - 10Mb, with a median size of 5Mb"
  (lines 173-180). What the measurement counts: an average "over millions of cells" accumulated over "24 hours",
  "not suitable for exact time related positioning" (lines 167-169); the zero of the log-ratio scale is not known, only
  relative preference (lines 184-188).
- Conditions: as above for the measurement.
- Cannot do: open: how lamina and LADs interact, "attractions ... or ... repulsion of the interior"; why and how genes
  along LADs are repressed (lines 397-401).
- Depends on: none.
- Place: 22.2.1-22.2.2 lines 92-105; 22.4.1 lines 160-212; 22.8.1 lines 395-401.

## P18-31. Two global kinds of region read off the contact map: near in sequence means near in space; like meets like (X-129; CH1, CH12, CR-A)
- What it is: in the read-count matrix O, "the element Oi,j indicates the number of reads corresponding to an
  interaction between positions i and j. A strong diagonal is clearly present, and indicates that regions that are close
  together in 1D are also likely to interact in 3D." The matrix is normalised for genomic distance into enriched and
  depleted interactions; to compare the two-dimensional matrix with one-dimensional tracks "Principal Component Analysis
  (PCA) must be used". Two global types: A "open chromatin, gene richness, and active chromatin marks"; B "closed
  chromatin, and is gene poor". "Both types of regions are primarily self-interacting and interactions between the two
  types are infrequent."
- Law: none stated beyond the rule quoted (1D near, 3D likely).
- Sizes: none stated.
- Conditions: "Errors ... may occur when the assumptions of the technique are violated: for example, the assumption
  that the reference genome is correct, which may not be true in the case of a cancerous cell" (lines 219-221).
- Cannot do: open: "What is the biological basis of compartments" (line 405).
- Depends on: P18-32.
- Place: 22.4.2, lines 214-240.

## P18-32. Bias as multiplicative factors per locus, removed by matrix balancing (X-129; CH11)
- What it is: three stages add bias, each a function of a local property: one depends on the density of recognition
  sites (sparse regions under-represented, enriched regions over-represented); one on fragment length; sequencing on
  sequence composition ("GC richness and presence of repeats"). Products with far-apart sites come as much larger
  fragments and are removed. The remaining biases are corrected either explicitly per factor or implicitly: "The biases
  are only assumed to be multiplicative. This is solved by matrix balancing, or proportional fitting by an iterative
  correction algorithm."
- Law: explicit: "P (Xa,b) = Pprior · Flen(alen, blen) · Fgc(agc, bgc) · M (a) · M (b)" (line 275; the dots are lost in
  the plain copy), with Flen the effect of fragment size, Fgc of G/C content, M of sequence uniqueness on mappability
  (lines 271-272). Implicit: "Oi,j = Bi · Bj · Ti,j where the sum of all relative contact probabilities Ti,j for each bin
  equals 1" (lines 278-279; the plain copy reads "Oi,jj").
- Sizes: none stated.
- Conditions: holds only under the assumption that biases are multiplicative (line 280). One check against
  recognition-site bias: compare results from several different cutting enzymes (line 261).
- Cannot do: none stated.
- Depends on: none.
- Place: 22.5.1-22.5.2, lines 248-281.

## P18-33. From contacts back to a shape is an ill-posed inverse problem; population averages make shapes unstable (X-129; CH11)
- What it is: models combine inter-locus contacts with known distances to nuclear landmarks; "a lot of uncertainty
  remains in current 3D-models because the data is gathered from millions of cells"; the problems are "the large amount
  of data necessary to construct models and the different dynamics between an individual cell and a population, which
  lead to unstable models". "we cannot generate a direct relationship between contact probability and spatial distance
  (i.e. contact probability != spatial distance)". "Modelling, however, is an inverse problem, it is harder to go one way
  than the other ... it is easier to go from protein structure to a protein contact map than vice versa."
- Law: "contact probability != spatial distance" (line 379).
- Sizes: data from "millions of cells" (line 290).
- Conditions: modelled so far: the yeast genome and the beta-globin locus (lines 377-378).
- Cannot do: a structure cannot be read directly from a contact map (lines 381-383); "Next generation modeling is
  trending towards using single cell genomics" (lines 292-293).
- Depends on: P18-31.
- Place: 22.5.3 lines 286-293; 22.7.2 lines 374-383.

## P18-34. A constant core and a variable part of the edge contacts; the variable part moves inward as cells specialise (X-129; CH6)
- What it is: across three isogenic cell types along one differentiation path (dividing undifferentiated, half
  differentiated, fully differentiated), "some areas switched from being Lamina Associated Domains to being interior
  domains"; transcription rises with differentiation, matching the move from the lamina (not expressed) to the interior.
  Yet the maps of the three cells and an independent fibroblast are highly similar: "A core chromosome architecture was
  found". Across species the core is conserved; "A-T content has been found to be a strong predictor for lamina
  association within core architecture"; the core LAD structure "is similar to an isochore structure (a large uniform
  region of DNA)".
- Law: AT content predicts lamina association within the core (line 340); no formula.
- Sizes: "about 70% of the chromosome being constitutive (cLad/ ciLAD) and 30% ... facultative(fLAD)" (lines 316-317);
  mouse-human "83% concordance between the two genomes (91% for the constitutive regions; 67% for the facultative
  regions)" (lines 335-336). Domains identified with hidden Markov models (line 315). Open question: "30% of the genome is
  variable between cell types" (line 397).
- Conditions: the AT rule holds "within core architecture" (line 340).
- Cannot do: "how are we able to differentiate these differences" (line 397).
- Depends on: P18-30.
- Place: 22.6.1-22.6.3, lines 303-342.

## P18-35. Two fold states by phase of the cycle; edge position re-dealt at random to daughter cells (X-129; CR-D, CR-F)
- What it is: "Highly compartmentalized and cell-type specific conformations are almost entirely limited to interphase.
  During the transition into metaphase, chromosomes enter a locus and tissue-independent folding state." During
  division about 30 % of LADs sit along the periphery; "this laminar positioning is stochastically inherited by child
  cells". After division "cells retain their original organization", yet "there may be a large difference in
  organization between the parent and daughter cells. Certain global properties, like chromosome territories, are
  conserved, but organization at a finer detail may greatly differ."
- Law: none stated.
- Sizes: "approximately 30% of LADs" at the periphery during the mitotic process (line 363).
- Conditions: none stated.
- Cannot do: organisation during mitosis "is not well understood" (lines 358-359); the parent-daughter question is open,
  for single-cell work (lines 441-442).
- Depends on: P18-30.
- Place: 22.7.1 lines 356-366; "Single Cell Experiments" lines 433-442.

## P18-36. Placement before silencing; tethering silences half; the edge binds DNA directly (X-129; CH9, CH13)
- What it is: on which comes first, position or expression change: in cells going through several rounds of
  differentiation, "some regions will localize to the lamina in the first differentiation but won't become repressed
  until the second differentiation". Forcibly tethering a region to the lamina: "in half of the cases the region would
  become inactive and in the other half it wouldn't". Protein-free DNA fragments mixed with purified lamina proteins
  bind "a very similar pattern as the LADs. This tells us that lamina directly binds to DNA. However, this does seem to
  vary between species." The "body guard hypothesis" (1975): inactive DNA at the periphery guards active regions
  "from foreign dangers like viruses or free radicals"; tests "have produced circumstantial results, and the question
  remains open".
- Law: none stated.
- Sizes: half of tethered regions silenced (line 451); hypothesis dated 1975 (line 430).
- Conditions: tethering results "inconclusive" (line 450).
- Cannot do: "In chromosomal changes do localizations or changes in expression happen first?" is answered only
  "(partially)" (lines 421-427).
- Depends on: P18-30, P18-34.
- Place: 22.8.3 lines 413-455.

## X-130. Saarland University, "Problem-oriented bioinformatics" WS 2021/22, lecture 7 "Hi-C data analysis" (speaker notes)

The plain copy holds the speaker notes of 38 slides (the slide pictures are not in the text layer; slide numbers are
the numerals at the right margin, each closing its slide's notes). The steps of the bench methods (slides 3 and 27,
lines 25-44 and 289-303) are not written; what they count is kept. Legacy encoding: a few symbols are replacement marks
(line 36 "frequency ?" is one quarter by the context; line 203 the correlation symbol).

## P18-37. Territories, a freer core for the gene-rich, and a stiff edge (X-130 saarland-hic-v7; CR-E, CR-F)
- What it is: at the whole-genome level "many contacts exist within individual chromosomes and few contacts exist
  between chromosomes"; "Each chromosome is located in a particular territory". "Possibly, the nuclear core provides
  more conformational freedom to pack and unpack the chromatin. Here, one finds chromosomes containing many genes.
  Gene-poor chromosomes tend to be at the periphery". The nuclear membrane is double, filaments attach outside, the
  lamin meshwork inside: "This architecture suggests that the nuclear membrane will be quite stiff. Any molecule that
  comes close to this stiff membrane will probably experience a reduced conformational flexibility."
- Law: none stated.
- Sizes: "the 2 m long nuclear DNA" into a nucleus of "diameter ca. 6 micrometer in mammalian cells" (lines 3-5).
- Conditions: both the freer core and the stiff edge are stated as "Possibly" / "suggests" (lines 56, 67).
- Cannot do: none stated.
- Depends on: none.
- Place: slides 1, 4, 5; lines 1-5, 47-69.

## P18-38. Sub-megabase domains as triangles of enriched contact, lined up with one-dimensional marks (X-130; CR-B, CH12)
- What it is: "chromosomes are spatially segregated into sub-megabase scale domains, called topologically associating
  domains (TADs)", seen "as triangles in Hi-C maps, in which regions within the same TAD interact with each other much
  more frequently than with regions located in adjacent domains". "The spatial partitioning of the genome into TADs
  correlates with many linear genomic features such as histone modifications and coordinated gene expression." In the
  figure the domains contain "either actively expressed genes or inactive genes", the inactive drawn with looser
  contacts.
- Law: none stated.
- Sizes: "sub-megabase scale" (line 82); illustration of "a 28 Mb region of the 242 Mb long chromosome 2" with five
  domains (lines 72-75).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: slides 6-7, lines 72-89.

## P18-39. Loops that bring a distant switch to its gene; gene loops; anchors at genes that differ by cell type (X-130; CR-B)
- What it is: in vertebrates enhancers "are separated from their target genes by relatively long distances along the
  linear genome. In order to elicit its effect, an enhancer is brought into close spatial proximity with its target
  promoter through the formation of a 'chromatin loop'"; in the map such a loop is a peak off the dense near-diagonal.
  A "gene loop" (mainly yeast): the end of a gene "loops back to make contact with its own promoter", "suggested to
  reinforce the directionality of RNA synthesis". "Anchors of cell-type-specific loops are often the promoters of
  differentially expressed genes and contain binding sites for the architectural protein CTCF." Co-regulated active
  genes (mouse) and Polycomb-repressed genes (fly, then mammals) also associate in space.
- Law: none stated.
- Sizes: none stated.
- Conditions: gene loops "primarily identified in yeast" (line 103).
- Cannot do: none stated.
- Depends on: P18-38.
- Place: slide 8, lines 92-111.

## P18-40. Resolution is set by the size of the cut pieces and then traded for noise by binning (X-130; CH5, CH11)
- What it is: "The size of restriction fragments determines the resolution of interaction mapping." An enzyme with a
  6 bp recognition sequence cuts on average once every 4^6 bp in a random sequence; a 4 bp site gives shorter fragments
  and finer mapping. Counts are kept per fragment end but analysed in "genomic bins, i.e., a continuous partitioning of
  the genome in intervals of fixed size"; bins "allow achieving a more robust and less noisy signal in the estimation of
  contact frequencies, at the expense of resolution".
- Law: average spacing "4^6 = 2^12 = 4096 bp" for a 6 bp site, each base at frequency one quarter (lines 33-37).
- Sizes: "~ 1 million fragments in the human genome" for a 6 bp cutter (lines 33-34); bins "ranging from 1 kb to 1 Mb"
  (lines 140-141).
- Conditions: the 4096 bp spacing assumes "a random sequence" (line 36).
- Cannot do: binning loses resolution (line 143).
- Depends on: none.
- Place: slide 3 lines 29-38; slide 10 lines 135-143.

## P18-41. Contact falls as the inverse of distance; the chain bends freely beyond ~150 bp (X-130; CR-E, CH1)
- What it is: "on a length scale of many kb, the frequency decays with the inverse of the distance. For this, we
  consider DNA as a 'cooked spaghetti'." Reason given: DNA's stiffness is its persistence length, "the scale over which
  a polymer (such as DNA) remains roughly unbent in solution"; "on length scales of kb, thermal fluctuations result in
  spontaneous bending of the DNA and the DNA can indeed be considered as a cooked spaghetti".
- Law: contact frequency proportional to the inverse of genomic distance, "on a length scale of many kb" (lines
  160-161); stated with the question "But is this true?" (line 163).
- Sizes: persistence length "~50 nm (~150 bp)" (line 167).
- Conditions: holds above the persistence length, on kb scales (lines 167-169).
- Cannot do: none stated.
- Depends on: none.
- Place: slide 12, lines 153-169.

## P18-42. One specific contact drags its neighbours along: keep only the highest peak (X-130)
- What it is: "If a specific contact is formed in one location, neighboring regions are also close to the 'opposite'
  DNA regions. This may lead to the formation of non-specific contacts between adjacent regions which would not form if
  the specific contact had not formed." Rule given: "only the highest peak should be considered ... and the other peaks
  should be omitted from the analysis."
- Law: the rule quoted (lines 176-177).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P18-41.
- Place: slide 13, lines 172-177.

## P18-43. Spurious pairs removed before counting: chimeric reads, duplicates, unligated and uncut pieces, off-site products (X-130; CH11)
- What it is: a read spanning the ligation junction matches two genomic places ("chimeric reads"). Filters: reads of
  "low alignment quality or PCR artifacts, i.e., multiple read pairs mapped in the same positions"; pairs whose distance
  to the next restriction site does not fit the expected fragment size; pairs "mapped on the same fragment, thus resulting
  from lack of ligation or self-ligation events"; pairs whose orientation and distance fit "an undigested chromatin
  fragment". Some pairs come from "nonspecific cleavage sites rather than restriction fragment ends" and are "not useful
  for the analysis"; they map uniformly over fragments instead of near a site, and are discarded.
- Law: none stated.
- Sizes: "22% of the trans read-pairs in the HindIII experiment and 12% in the NcoI experiment" mapped with a uniform
  distribution, against the majority "within 500 bp (the size selection parameter) of the nearest restriction site"
  (lines 186-190).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P18-40.
- Place: slide 9 lines 114-132; slide 14 lines 180-193.

## P18-44. Bias removal, explicit or implicit; use both so that no finding depends on the method (X-130; CH11, P18-32)
- What it is: technical variables change contact probability "in a purely technical fashion": GC content near the
  fragment ends ("a source of incompatibility between the replicates"), mappability (genomic uniqueness) of fragment
  ends, and fragment properties. Explicit correction (HiCnorm) models three biases "by an independent variable x, y and
  z" in a Poisson regression and divides the raw counts by the estimated Poisson rate of loci j and k. Implicit
  correction ("Vanilla coverage"): "two DNA loci having each a high contact frequency in principle also have a
  relatively high chance of making contacts to eachother. Thus, one normalizes the contact frequency A-B by the product
  of the individual contact frequencies"; the iterative variant repeats because normalising one row "will affect its
  total contact frequency", so the factor changes in the next round, until the matrix is balanced. Not covered by the
  explicit model: the cutting enzymes "are biased towards cutting at open chromatin regions". Recommendation quoted:
  conduct analyses "using both types of bias-removal approaches, as this eliminates the possibility of making a discovery
  that is dependent on the type of bias-removal method".
- Law: implicit: contact A-B divided by the product of the contact totals of A and B, iterated (lines 250-258);
  explicit: Poisson regression on three bias variables (lines 219, 227-228, 233-234), no formula in the notes.
- Sizes: GC bias maps of the two enzymes "inversely correlated (element-wise ? = -0.14)", "a partial explanation for a
  global low correlation between the derived trans-contact maps" (lines 202-204). Mappability score: share of
  artificial 50 bp reads, one every 10 bp, mapped uniquely (quality > 30) within a 500 bp window from the fragment end
  (lines 210-215). GC measured over "the 200 bp next to the restriction site" (line 200).
- Conditions: none stated.
- Cannot do: "So far, no extensive comparisons of the different methods have been reported" (line 262).
- Depends on: P18-43.
- Place: slides 15-25, lines 196-270.

## P18-45. A silent chromatin kind marked by a few of many proteins (X-130; CH8)
- What it is: in place of the two-way division into heterochromatin and euchromatin, a finer classification was sought
  from binding profiles of many chromatin proteins in one fly cell line. "the majority of silent genes in the genome are
  located in BLACK chromatin"; BLACK chromatin "is almost universally marked by four of the 53 mapped proteins", with
  three more "frequently present".
- Law: none stated.
- Sizes: 53 proteins mapped; four mark the silent kind (lines 309, 318-319).
- Conditions: one embryonic fly cell line (Kc167) (line 310).
- Cannot do: none stated.
- Depends on: none.
- Place: slide 28, lines 306-320.

## P18-46. Shape as a population of structures that together, not singly, fit contacts and edge data (X-130; CH11, P18-33)
- What it is: two independent observations: A, a matrix of contacts between pairs of regions, and E, a vector with an
  entry per region (contact with the nuclear edge). Chromatin is modelled as "a linear sequence of N spheres
  representing N domains", 2N for a diploid genome. "Likely, there does NOT exist a single chromatin conformation where
  every genomic region only occupies a single, fixed spot"; it is "an ensemble of conformations that can interconvert
  and will be visited over time", modelled as "a population of M genome structures. Not every single structure needs to
  be compatible with the observed data A and E, but rather the full population". A sub-problem: "to assign which of the
  M structures belongs to which chromatin contacts". "it is practically impossible to generate genome structures 'ab
  initio' ... that simultaneously fulfil all experimental constraints"; so contact restraints are added piecewise,
  then the edge restraints. Domains carry four functional classes: "null, active, Polycomb-group (PcG), and
  HP1/centromere". Predictions were checked against independent imaging: satellite repeats of chromosomes X and 4 "more
  often closer to each other" than X and 2 or 2 and 4, and X and 4 nearer the periphery than 2, as in the model
  population.
- Law: none stated (compatibility is demanded of the population, lines 358-359).
- Sizes: N spheres, 2N per diploid structure, M structures (lines 348-357); four classes (lines 383-385).
- Conditions: fly genome, where both data sets existed (lines 329-331); a figure shows "only ... a single structure
  snapshot of the conformational population" (lines 386-387).
- Cannot do: ab initio generation of structures fitting all constraints at once is "practically impossible" (lines
  368-370).
- Depends on: none.
- Place: slides 26-37, lines 273-397.

## X-125. Bergtrom, Basic Cell and Molecular Biology, 8.4 "Genes and Chromatin in Eukaryotes" (LibreTexts textbook page)

The plain copy holds site navigation and macros (lines 1-252), a short body (254-315) and site matter (317-352). The
figures are not in the text layer. The body describes how the levels were found by extraction; those steps (lines
272-291 in part, 299-310 in part) are not written, only what they showed.

## P18-47. Two interphase states set access: open where work is done, closed where proteins cover the DNA (X-125 libretexts-bergtrom-8.04-genes-chromatin; CH10, CH9)
- What it is: "Chromatin is maximally condensed during mitosis, forming chromosomes. During interphase, chromatin
  exists in more or less condensed forms, called Heterochromatin and euchromatin respectively. Transition between these
  chromatin forms involve changes in the amounts and types of proteins bound to the chromatin, and ... can occur during
  gene regulation, i.e., when genes are turned on or off. Active genes tend to be in the more dispersed euchromatin so
  that enzymes of replication and transcription have easier access to the DNA. Genes that are inactive in transcription
  are heterochromatic, obscured by additional chromatin proteins present in heterochromatin." Bacterial DNA, by
  contrast, is "relatively 'naked' - not visibly associated with protein".
- Law: none stated.
- Sizes: none stated.
- Conditions: the experiments that demonstrate it are deferred to "a later chapter" (line 262).
- Cannot do: none stated.
- Depends on: P18-48.
- Place: lines 254-262.

## P18-48. Three levels of packing: beads on a string, the 30 nm coil, higher-order packing to the division chromosome (X-125; P18-21, P18-23)
- What it is: "1. DNA wrapped around histone proteins form nucleosomes in a 'beads on a string' structure. 2. Multiple
  nucleosomes coil (condense), forming 30 nm fiber (solenoid) structures. 3. Higher-order packing of the 30 nm fiber
  leads to formation of metaphase chromosomes seen in mitosis & meiosis." Division chromosomes are "the 'highest
  order', most condensed form". Histones are basic proteins whose positive side chains bind the negatively charged DNA
  backbone; DNA wraps "an octamer of histones (2 each of 4 of the histone proteins)". Cutting the string between beads
  leaves shorter filaments and then single beads, which gave the repeat unit. The bead string folds into the 30 nm coil
  when the salt concentration of the preparation is raised.
- Law: none stated.
- Sizes: nucleosomes "separated by a 'linker' DNA stretch of about 80 base pairs"; DNA wrapped in each nucleosome "about
  147 base pairs long" (lines 294-295; X-126 gives about 50 bp linker and 146 bp, X-129 147 bp); "About a gram of
  histones is associated with each gram of DNA" (lines 302-303); beads-on-a-string filament "10 nm" (line 288); coil "30
  nm" (lines 268, 285, 303); five histone proteins (line 299).
- Conditions: the levels were found in extracted chromatin (lines 272-286); this text does not say whether the 30 nm
  coil exists in the living cell (X-126 lines 538-539 say it is not confirmed in vivo).
- Cannot do: none stated.
- Depends on: none.
- Place: lines 264-305.

## P18-49. Without the spools the DNA loops out from a protein scaffold along the chromosome's axis (X-125; P18-9)
- What it is: removing the histones from division chromosomes leaves DNA with non-histone proteins: "DNA freed of the
  regularly spaced histone-based nucleosomes, loops out, away from the long axis of the chromatin. Dark material along
  this axis is a protein scaffolding that makes up what's left after histone extraction. Much of this protein is
  topoisomerase, an enzyme that prevents DNA from breaking apart under the strain of replication."
- Law: none stated.
- Sizes: none stated.
- Conditions: seen in metaphase chromosomes after histone removal (lines 309-310).
- Cannot do: none stated.
- Depends on: P18-48.
- Place: lines 307-313.

