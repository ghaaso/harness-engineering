# The immune repertoire: account of five course texts (reader P33, step 2 of the kit's final-design round, 2026-12-10)

In the field's own terms only. Nothing carried over to software, no judgment, no design. No laboratory procedure is
written: the texts are read for how a large population of cells is generated, tested, selected, activated and
removed, with its sizes. Where a mechanism is already in `research-tree/build/units/kit-redo/FIELD-TREE-immune.md`
(round-2 names IM1 to IM15, this round's IR-A to IR-H), the entry carries that name and gives what the account
lacks. The account named the seven `mit-hst176-*` files as unread (its line 143); none of the five read here had
an entry.

All five are lecture notes or slides of one course: Harvard-MIT HST.176 "Cellular and Molecular Immunology", fall
2005 (MIT OpenCourseWare). They are teaching texts: they state mechanisms and a few figures, mostly without the
study behind a figure. Places are line ranges of each text's plain copy (`text.txt` beside `orig.pdf` under
`C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\tree\immune\<key>\`). The plain copies come
from slide and note PDFs; figure labels are broken into fragments and some symbols (Greek letters) are lost; where
that touches a quotation it is said.

| id | key | lines in plain copy | lines read | entries written |
|---|---|---|---|---|
| X-171 | mit-hst176-b_lymphocytes | 506 | 1-506 | P33-1 to P33-10 |
| X-173 | mit-hst176-hdt_lymph_act | 653 | (pending) | |
| X-176 | mit-hst176-t_lymphocytes | 338 | (pending) | |
| X-172 | mit-hst176-hdt_b_lympho | 484 | (pending) | |
| X-170 | mit-hst176-apoptosis | 347 | (pending) | |

---

# X-171 mit-hst176-b_lymphocytes (Pillai, lecture notes "B Lymphocyte Development and Activation", 26 Sept 2005)

## P33-1. Tested when made (IM5): a self-check of the freshly built receptor gates survival, with no outside ligand (X-171 mit-hst176-b_lymphocytes)
- What it is: after the heavy-chain gene segments are joined, only cells whose join is in frame (and so can make a
  heavy-chain protein) survive and proliferate ("positive selection I"). The check is done by the pre-B receptor
  (membrane heavy chain + surrogate light chains + the Ig-alpha/beta pair), which is assembled inside the cell and
  signals without any identified ligand: it exists "not to respond (like most receptors) to external clues, but to
  monitor if the "right" kind of rearrangement has taken place within a given cell". The receptor is "largely
  intracellular" and "likely ... signals constitutively, being triggered by the act of pre-antigen receptor
  assembly". A block of this step (a defective kinase, Btk) stops the pre-B to B transition.
- Law: none stated as a formula. Rule: a cell passes only if its own rearranged product can be assembled into the
  check receptor ("truncated immunoglobulin heavy chains lacking ligand binding regions can participate in the
  generation of pre-B survival and progression signals", lines 108-111).
- Sizes: "Approximately one-third of developing pre-B cells in the bone-marrow make in-frame V to DJH
  rearrangements and these cells are positively selected" (lines 24-26).
- Conditions: needs the membrane heavy chain, the surrogate light chains, Ig-alpha/beta, Syk and (in man, "not
  critically so in mice") Btk (lines 86-89). Fails when Btk is defective (X-linked agammaglobulinemia; lines 89-91,
  404-406).
- Cannot do: the text says a ligand is "formally possible" and not ruled out (lines 107-108); the involvement of
  Src-family kinases lacks "formal evidence" (lines 92-96).
- Depends on: P33-2 (the same signal shuts the locus).
- Place: opening section and "Cell selection and allelic exclusion mediated by the pre-B receptor"; lines 20-35,
  37-120, 397-406.

## P33-2. One receptor per cell: the check signal shuts further building at the other copy (allelic exclusion) (X-171 mit-hst176-b_lymphocytes)
- What it is: the pre-B receptor signal that selects the cell also stops further heavy-chain rearrangement, so that
  a cell expresses one heavy chain only ("allelic exclusion at the IgH locus"). The same signal may start light-chain
  rearrangement. A productive light-chain join marks the next stage (immature B cell).
- Law: none stated. Stated means: "Allelic exclusion may be regulated by both the inactivation of RAG activity as
  well as accessibility to the heavy chain gene locus. Phosphorylation of RAG-2 may be critical for its
  ubiquitination and subsequent proteasomal degradation" (lines 408-413).
- Sizes: none stated.
- Conditions: requires pre-BCR signalling (lines 27-29, 407-408).
- Cannot do: the text names allelic and isotypic exclusion as to be distinguished (study question 1, lines 493-495)
  but does not explain isotypic exclusion.
- Depends on: P33-1.
- Place: lines 27-29, 96-100, 407-416.

## P33-3. Rewrite rather than discard: a self-reactive new cell replaces its receptor (receptor editing) (X-171 mit-hst176-b_lymphocytes)
- What it is: an immature B cell whose receptor is strongly cross-linked by a multivalent self-antigen in the bone
  marrow is given "another chance" or chances: it makes further rearrangements, mainly of light-chain genes, and
  "the next V to J rearrangement that it makes will delete out and replace the previously rearranged VJ unit". The
  cell may then carry a receptor that is no longer triggered by self, so that it "will both evade elimination as
  well as have the potential to be a useful citizen in a future pathogen directed immune response".
- Law: none stated. Rule: a strong cross-linking signal at the immature stage triggers editing; the new join
  deletes the old one (lines 141-151).
- Sizes: none stated.
- Conditions: multivalent self-antigens (polysaccharides, membrane proteins, membrane glycolipids) that "can access
  the bone marrow" (lines 127-130, 159-161). Editing can be at light-chain genes "or at the heavy chain locus"
  (lines 421-423).
- Cannot do: for soluble self-antigens other means ("anergy and follicular exclusion") "may be relevant at least
  for a subset" and are left to a later section (lines 162-165); that section is not in this text.
- Depends on: P33-4 (the alternative outcome).
- Place: "Clonal deletion and receptor editing during B cell development in the bone-marrow", lines 122-165;
  summary lines 417-423.

## P33-4. Tested when made (IM5): deletion of self-reactive new cells, and its standing (X-171 mit-hst176-b_lymphocytes)
- What it is: cross-linking of the receptor of an immature B cell by self-antigen "may induce apoptosis", "clonal
  deletion or negative selection". Early transgenic studies suggested strong cross-linking at the immature stage
  eliminates the cell.
- Law: none stated.
- Sizes: none stated.
- Conditions: immature stage; multivalent self-antigen; strong cross-linking (lines 130-141).
- Cannot do: "Is deletional tolerance a "physiologically" relevant phenomenon in the B lineage? At present the jury
  is still out on this issue - the weight of the more recent evidence favors the view that multivalent
  self-antigens that can access the bone marrow probably induce tolerance by provoking antigen receptor signal
  mediated receptor editing" (lines 156-161).
- Depends on: P33-3.
- Place: lines 125-161, 417-420.

## P33-5. A second positive selection and heavy attrition on the way out; signal strength sets the kind of cell (X-171 mit-hst176-b_lymphocytes)
- What it is: after deletion or editing, immature B cells are also positively selected: the receptor is "tickled"
  to let the cell emerge into the periphery ("positive selection II"). Most new B cells live days; a proportion
  become long-lived and recirculate. "The strength of BCR signaling determines in part whether a B cell matures into
  a marginal zone B cells, a follicular B cell, or a B-1 B cell." Some studies raise that selection into the
  long-lived pool may be non-random, by receptor specificity.
- Law: none stated as formula; rule: strength of receptor signal -> lineage (in part) (lines 187-190).
- Sizes: "Of the large number of B cells generated in the bone marrow every day (about 10^8) cells only about
  10-15% actually make it to the periphery" (lines 173-175; the plain copy prints "108", the exponent lost in
  conversion). Life-span of most new cells "measured in days"; long-lived naive cells "may recirculate in the
  periphery for 6-8 weeks" (lines 176-179). Emergence into the periphery "2-3 days after the pre-B cell stage"
  (lines 424-426).
- Conditions: transition to the mature stage "requires BCR signaling: Syk is required for follicular entry while
  Btk is needed for peripheral maintenance"; maturation correlates with higher IgD (lines 428-432).
- Cannot do: why positive selection matters for B cells "has not been readily apparent" (lines 171-173); the
  non-random selection into the long-lived pool is "raised in some studies" only (lines 179-183).
- Depends on: P33-1, P33-4.
- Place: "Positive selection II and peripheral maturation", lines 166-190; summary 424-432.

## P33-6. Guards at the moment of use (IM6): two routes of activation, each with its own second signal and its own reach (X-171 mit-hst176-b_lymphocytes)
- What it is: (a) T-independent: multivalent antigens (bacterial polysaccharides, LPS) trigger B cells "with little
  or no T cell help"; the second signal comes from Toll-like receptors responding to pathogen-associated molecular
  patterns. The cell is "not generally triggered to go through the processes of isotype switching and affinity
  maturation": the antibodies are "mainly of the IgM class and of relatively low affinity". B-1 and marginal-zone B
  cells are "pre-activated populations that respond rapidly" to such antigens. (b) T-dependent: protein antigen is
  taken in by the receptor, cut into peptides and shown on MHC class II to a cognate helper T cell; the T cell's
  CD40 ligand (trimeric, membrane-bound, on activated helper cells) gives "Signal Two" through CD40, with the IL-4
  receptor among the most critical receptors; cytokines add signals. Only this route forms germinal centres, where
  switching and somatic mutation happen.
- Law: none stated as formula. Rules: TI: receptor cross-linking + TLR signal -> IgM, low affinity, no maturation;
  TD: receptor + presented peptide to a helper T cell + CD40L/CD40 -> germinal centre, expansion, switching,
  mutation (lines 192-237).
- Sizes: "Within 1-3 weeks after exposure to thymus-dependent antigen ... activated B cells migrate from focal
  aggregates into follicles to generate germinal centers" (lines 436-440).
- Conditions: fails when the CD40L/CD40 pair is absent: "T-B collaboration is abrogated" (X-linked hyper IgM),
  and "germinal center formation, isotype switching, and affinity maturation fail to occur" (lines 238-241,
  364-368); the same picture with recessive CD40 defects and AID defects (lines 444-447).
- Cannot do: none stated.
- Depends on: P33-7, P33-8 (what the TD route opens).
- Place: "T-independent B cell activation", "T-dependent pathways of B cell activation", lines 192-241; summary
  433-474.

## P33-7. The output class is swapped by deletion while the matching part is kept (isotype switching), steered by local signals (X-171 mit-hst176-b_lymphocytes)
- What it is: the rearranged VDJ unit (which carries the match) is moved from beside the IgM constant region to
  beside another constant region by a "deletional recombination event" between switch regions; the DNA between is
  looped out. Which class is chosen is steered by cytokines from helper T cells: IL-4 "may ... help drive class
  switching to IgE", a high local concentration of TGF-beta to IgA. A transcript is started from an I-region
  promoter upstream of the targeted constant region; cytokines "induce accessibility of specific loci".
- Law: none stated. Rule: CD40 signal is required ("essential for expansion, somatic mutation and isotype
  switching"); a cytokine selects the target constant region (lines 244-251, 451-453).
- Sizes: switch regions "contain multiple repeats of GAGCT and TGGGG" (lines 299-301). No other number.
- Conditions: requires CD40 signalling and AID (lines 323-325, 449-453).
- Cannot do: "Very little is known at present about this recombinase"; "The nature of the switch recombinase is not
  known. AID is required for isotype switching in an incompletely understood manner" (lines 321-325, 449-451).
  That the spliced RNA is part of the recombinase is "postulated" (lines 317-321).
- Depends on: P33-6 (TD route), P33-9 (AID).
- Place: "Isotype switching", lines 243-325 (figure 2 at 260-297 is broken in the plain copy); summary 448-453.

## P33-8. Rewriting in rounds on copies (IM7): mutation in one zone, selection by held antigen in another, most die (X-171 mit-hst176-b_lymphocytes)
- What it is: somatic mutation happens in proliferating activated B cells (centroblasts) in the dark zone of the
  germinal centre; it produces "a number of B cell clones with altered affinity for the original immunogen". In the
  light zone the mutated cells (centrocytes) meet antigen held on follicular dendritic cells; "most of these B
  cells ... will undergo apoptosis. Only those centrocytes that express high-affinity BCRs are selected by antigen
  on FDCs ... in the apical light zone". The selected cells become memory cells and plasma cells.
- Law: none stated. Rule: "Clones with the highest affinity for antigen are selected and expand" (lines 344-346).
  The mutated stretch: "starts from the 5' end of the rearranged V gene. The 3' border of the segment that is
  mutated is variable, and mutation can spread into the adjacent intron. There is a strand bias" (lines 336-342).
- Sizes: none stated (no rate, no number of rounds, no share surviving; "most" die, line 460).
- Conditions: only in T-dependent responses (lines 469-470); needs AID (lines 454-457).
- Cannot do: none stated.
- Depends on: P33-6, P33-9.
- Place: "Cell selection in germinal centers and affinity maturation", lines 329-346; summary 454-465.

## P33-9. The mutation engine: a targeted deaminase whose damage is resolved in two ways, the second error-prone (X-171 mit-hst176-b_lymphocytes)
- What it is: AID (activation-induced cytidine deaminase), induced in a T-dependent way in activated B cells,
  works with the single-strand DNA binding protein RPA "to deaminate Cs in single stranded DNA (generated during
  transcription)". "The conversion of Cs in hotspots to Us is a critical event in both somatic mutation and isotype
  switching." The U is either fixed as T after replication, or removed by uracil N-glycosylase, leaving an abasic
  site "repaired in an error prone manner generating all other possible substitutions".
- Law: none stated as formula; rule: C -> U at hotspots in transcribed single-stranded DNA; outcome C->T by
  replication, or any substitution by error-prone repair (lines 353-361).
- Sizes: none stated.
- Conditions: needs transcription (single strand), RPA, T-dependent induction (lines 351-354). Fails when AID is
  defective: the hyper-IgM picture (lines 445-447).
- Cannot do: none stated.
- Depends on: P33-6.
- Place: lines 348-361, 454-457.

## P33-10. The cost of the error-prone rewriting: most lymphomas come from cells that went through it (X-171 mit-hst176-b_lymphocytes)
- What it is: "The process of somatic mutation can be somewhat imprecise, leading to the generation of oncogenic
  point substitutions in certain genes such as the Bcl-6 gene."
- Law: none stated.
- Sizes: "Approximately 90% of all human lymphomas arise from activated B cells, and the majority of these tumors
  are derived from post-germinal center B cells" (lines 370-372).
- Conditions: none stated beyond activation and passage through the germinal centre.
- Cannot do: none stated.
- Depends on: P33-8, P33-9.
- Place: "B cell activation and disease", lines 363-375.

