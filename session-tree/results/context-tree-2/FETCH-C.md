# FETCH-C: chromatin (field 1) and adaptive immune repertoire (field 2)

Helper C, 2026-12-02. Texts are in `research-tree/build/teaching/context-tree/<directory>/` (original `src.*` and `text.txt`). Tool: `_tools-C/strip.mjs` (modes `xml`, `pmc`, `lt`) in the same folder.

| directory | exact URL | what it is | bytes original | chars / lines of text.txt | items of "must cover" (read off headings) |
|---|---|---|---|---|---|
| chromatin-rowley-corces-2018 | https://pmc.ncbi.nlm.nih.gov/articles/PMC6312108/ | Rowley, Corces 2018, "Organizational principles of 3D genome architecture", Nat Rev Genet (author manuscript); tutorial review | 262180 | 59282 / 104 | 1, 3, 5, 6 |
| chromatin-dekker-mirny-2016 | https://pmc.ncbi.nlm.nih.gov/articles/PMC4788811/ | Dekker, Mirny 2016, "The 3D genome as moderator of chromosomal communication", Cell (author manuscript); review | 280931 | 55602 / 109 | 1, 3, 5, 6 |
| chromatin-szabo-2019 | https://www.ebi.ac.uk/europepmc/webservices/rest/PMC6457944/fullTextXML | Szabo, Bantignies, Cavalli 2019, "Principles of genome folding into topologically associating domains", Sci Adv; review (open access, body XML only) | 232810 | 27962 / 48 | 1, 5 |
| chromatin-scitable-eukaryotic-chromosomes | https://www.nature.com/scitable/ebooks/essentials-of-cell-biology-14749010/122996796/ | Nature Education, Essentials of Cell Biology, 2.2 "DNA Is Extensively Compacted with Proteins: Chromosomes" (archived page); textbook chapter | 88436 | 9665 / 38 | 1 |
| chromatin-bergtrom-ch8-4 | https://bio.libretexts.org/Bookshelves/Cell_and_Molecular_Biology/Basic_Cell_and_Molecular_Biology_(Bergtrom)/08%3A_DNA_Chromosomes_and_Chromatin/8.04%3A_Genes_and_Chromatin_in_Eukaryotes | Bergtrom, Basic Cell and Molecular Biology, 8.4 "Genes and Chromatin in Eukaryotes"; textbook page (short, no headings) | 138575 | 5433 / 25 | 1, 2 (first lines name three levels, euchromatin and heterochromatin; no headings) |
| immune-altan-bonnet-2019 | https://arxiv.org/pdf/1907.03891 | Altan-Bonnet, Mora, Walczak 2020, "Quantitative immunology for physicists", Phys Rep; tutorial review; sections kept below | 4682573 | 101100 / 881 | 1, 3 (II.D, VI.A), 4 (III.A, VI.C), 5 (VIII), 6 (VII.C, VI.G) |
| immune-mayer-2015 | https://arxiv.org/pdf/1407.6888 | Mayer, Balasubramanian, Mora, Walczak 2015, "How a well-adapted immune system is organized", PNAS; paper with model; sections I to III only (appendices and references cut) | 2426398 | 36749 / 339 | 1, 3, 6 |
| immune-hogquist-tolerance-2012 | https://pmc.ncbi.nlm.nih.gov/articles/PMC3367546/ | Xing, Hogquist 2012, "T-cell tolerance: central and peripheral", CSH Perspect Biol; review | 267638 | 37585 / 95 | 4 |
| immune-gc-compartments | https://www.ebi.ac.uk/europepmc/webservices/rest/PMC8045557/fullTextXML | "Compartments and Connections Within the Germinal Center", Front Immunol; short review (open access) | 122965 | 7532 / 35 | 5 |

Totals of text.txt: chromatin 5 texts, 158,997 chars; immune 4 texts, 182,966 chars (above the 160 KB aim, under 200 KB).

## Section headings with line numbers (in text.txt)

**chromatin-rowley-corces-2018**: 4 Organizational Principles of 3D Genome Architecture; 22 Abstract; 25 Introduction; 29 Features of Chromatin Organization; 32 Figure 1 Models of chromatin organization; 38 Compartmental Domains and Transcription; 44 Formation of Compartmental Domains; 48 CTCF Loop Domains can be Explained by Extrusion; 51 Figure 2 Mechanisms of loop extrusion; 60 Mechanisms of Loop Extrusion; 67 CTCF loops versus Compartmental Domains in 3D organization; 70 Figure 3 Effects of CTCF, cohesin, or WAPL depletion; 77 CTCF Loops versus Compartmental Domains in Gene Regulation; 80 Figure 4 CTCF loops and enhancer-promoter interactions; 88 Conclusion and Future Perspectives; 91 Shrinking Genome Organization; 100 Key Points. (Lines 1-21 are title, authors, affiliations.)

**chromatin-dekker-mirny-2016**: 4 title; 23 Abstract; 27 Chromosomal communication; 32 Figure 1; 39 Physics of chromosomal communication; 42 Figure 2; 47 Short-range character of molecular interactions; 50 Polymeric nature of chromatin; 53 Localized dynamics of chromatin; 56 Difficulty to insulate interactions; 61 3D Genome Compartmentalization; 66 The 3D genome as censor; 73 3D genome as an active moderator; 77 Figure 3 Loop extrusion as a moderator; 90 Other communication in cis; 94 Topological machines; 101 3D genome and noisy and stochastic gene expression; 105 Other roles for cis-communications: mitotic chromosome condensation; 108 Outlook.

**chromatin-szabo-2019**: 2 INTRODUCTION; 6 TADs ACROSS SPECIES; 8 TADs in mammals; 12 TADs in Drosophila; 15 TADs in Caenorhabditis elegans; 18 TADs in plants; 21 Self-interacting domains in yeast; 24 TAD-like domains in bacteria; 27 General and specific features of TADs; 30 PHYSICAL NATURE OF TADs; 32 TADs and compartments; 40 TAD structure and dynamics; 43 TADs AND GENOME EVOLUTION; 47 CONCLUSIONS AND PERSPECTIVES. (Line 1 is a figure legend.)

**chromatin-scitable-eukaryotic-chromosomes**: 1 2.2 DNA Is Extensively Compacted with Proteins Chromosomes; 4 What Are Chromosomes?; 16 How Are Eukaryotic Chromosomes Structured?; 24 Why Is Complex Packing Critical for Eukaryotic Chromosomes?; 34 How Are Chromosomes Organized in the Nucleus?; 37 Conclusion.

**chromatin-bergtrom-ch8-4**: no headings (25 lines of running text).

**immune-altan-bonnet-2019** (kept: I; II.D; III.A, III.B; VI.A, B, C, F, G; VII.C; VIII.A, B, C): 1 I. INTRODUCTION; 70 II. PHYSICAL CHEMISTRY OF LIGAND-RECEPTOR INTERACTION (only D kept); 71 D. Receptor-antigen specificity; 132 III. ANTIGEN DISCRIMINATION; 134 A. T cells; 338 B. B cells; 349 VI. REPERTOIRES; 350 A. Size of immune repertoires; 487 B. Inference of the stochastic repertoire generation process; 509 C. Thymic selection and central tolerance; 575 F. Optimal receptor distribution; 590 G. Repertoire response to an immune challenge; 596 VII. LYMPHOCYTE POPULATION DYNAMICS; 599 C. Population dynamics model with external signals; 756 VIII. AFFINITY MATURATION; 761 A. Modeling the hypermutation process; 862 B. Cycles of selection; 871 C. Evolution of broadly neutralizing antibodies. Cut: II.A-C, IV, V, VI.D, VI.E, VII.A, VII.B, VII.D, VIII.D, IX-XIII. Text is `pdftotext` without `-layout` (the two-column page made `-layout` interleave columns); equations are garbled as the extractor gives them.

**immune-mayer-2015**: 19 I. DEFINITION OF THE PROBLEM; 85 II. RESULTS; 87 A. The optimal repertoire is more uniform than the pathogen distribution; 273 B. Cross-reactivity dramatically reduces diversity in the optimal repertoire; 296 C. The optimal repertoire can be reached through competition for antigens; 332 III. DISCUSSION. Same extraction note.

**immune-hogquist-tolerance-2012**: 3 T-Cell Tolerance: Central and Peripheral; 21 Abstract; 26 CENTRAL TOLERANCE; 29 Figure 1; 34 CLONAL DELETION; 43 THYMIC APCs: mTECs; 49 THYMIC APCs: DENDRITIC CELLS; 53 MOLECULAR MECHANISMS OF CLONAL DELETION; 61 CLONAL DIVERSION; 65 FACTORS IN THE DISTINCTION BETWEEN CLONAL DIVERSION AND CLONE DELETION; 72 PERIPHERAL TOLERANCE; 79 ANERGY; 86 TOLEROGENIC APCs; 90 PERIPHERAL DELETION; 94 CONCLUDING REMARKS.

**immune-gc-compartments**: 2 Introduction; 4 GC Cellular Evolution; 6 Germinal Center Initiation; 10 Class Switch Recombination Occurs During the GC Initiation Phase; 13 Mature GC Cellular Dynamics; 16 A Paradox; 19 Division of the DZ Into Two Discrete Cell States; 25 A New GC Model; 31 Selection in the LZ Also Determines Differentiation to PC and MB Cell Fates; 35 Conclusion.

## Not had, with reasons

- Chromatin item 4 (contact map as a measurement): no text has a heading for it; Rowley, Dekker and Szabo use the terms in their bodies (counts of "Hi-C / contact frequency / contact map": 18, 13, 6) but no dedicated teaching text on the matrix was taken.
- Chromatin item 2 (accessible/closed, how a region moves between states): only the short Bergtrom page and the Scitable chapter (figure legend) treat it; no university-depth text on state switching.
- Rowley-Corces, Dekker-Mirny and Xing-Hogquist: Europe PMC `fullTextXML` gave HTTP 500 (twice); taken from the PMC page HTML instead (served normally, no bot check).
- Perelson and Weisbuch 1997 (Rev Mod Phys): no open copy found (APS DOI page only; the Santa Fe Institute working-paper page gave no PDF).
- Kaiser's Unit 6 on bio.libretexts.org has no page on tolerance or affinity maturation (chapters 12, 13, 14, 16 listed; the relevant pages are those already on the PC). Boundless 11.10A "Clonal Selection and Tolerance" was fetched but its body did not parse; not used.
- Edinburgh "Somatic Hypermutation and Affinity Maturation" returned a JavaScript wait page; not taken. Europe PMC PMC5123673 returned an error page; not taken.
- Immune item 4, second signal and costimulation: only the anergy section of Hogquist and the antigen-discrimination section of Altan-Bonnet; no heading names it. Price of each error (autoimmunity against a missed pathogen): treated in the cost-function model of Mayer and in Altan-Bonnet VI.C; no dedicated text.
- Immune item 6 limits (immunodominance, original antigenic sin, holes in the repertoire): zero occurrences of "immunodominance" or "original antigenic sin" in all four texts; not covered.
- Immune item 5 affinity maturation: Altan-Bonnet VIII is a modelling section; the Frontiers review is short (7.5 KB); no textbook-level text on germinal-centre competition for help beyond these.
- No laboratory protocols were present in the kept sections; nothing was cut for that reason.
