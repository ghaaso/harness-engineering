# FETCH-A: field 1 (hippocampus-) and field 2 (dgca3-)

All text directories are under `research-tree/build/teaching/context-tree/`. Tools: `_tools-A/strip.mjs` (HTML), `_tools-A/xml.mjs` (Europe PMC XML). Fetched 2026-12-02. References, acknowledgements, journal-page headers, table bodies of Rolls were cut; no text held a laboratory protocol.

| directory | exact URL | what it is | bytes of original | text.txt chars / lines | "must cover" items (from its headings) |
|---|---|---|---|---|---|
| hippocampus-ccnbook-ed5 | https://github.com/compcogneuro/book/releases/download/v5.0.1/ccnbook_ed5.pdf | O'Reilly, Munakata, Frank, Hazy, Computational Cognitive Neuroscience, ed. 5; textbook chapter 7 "Memory" only | 18102393 | 49796 / 616 | field 1: 1, 2, 3 (7.3.2); field 2: 1, 2, 4 (7.2.x) |
| hippocampus-kumaran2016 | http://web.stanford.edu/~jlmcc/papers/KumaranHassabisMcClelland16FinalMS.pdf | Kumaran, Hassabis, McClelland 2016, "What Learning Systems do Intelligent Agents Need? Complementary Learning Systems Theory Updated", Trends Cogn Sci 20:512-534 (author's manuscript); tutorial review; cut after "Concluding Remarks" | 1334379 | 48553 / 696 | 1, 2, 3, 4 |
| hippocampus-squire2015 | https://pmc.ncbi.nlm.nih.gov/articles/PMC4526749/ | Squire, Genzel, Wixted, Morris 2015, "Memory consolidation", Cold Spring Harb Perspect Biol 7(8):a021766; review | 317184 | 68257 / 220 | 2, 3, 4 |
| dgca3-rolls2013 | https://www.ebi.ac.uk/europepmc/webservices/rest/PMC3812781/fullTextXML | Rolls 2013, "The mechanisms for pattern completion and pattern separation in the hippocampus", Front Syst Neurosci 7:74; review. Cut: the sections on CA1 and backprojections to neocortex and on temporal order encoding | 298685 | 82343 / 220 | 1, 2, 4 |
| dgca3-neurondynamics-ch17-s1 | https://neuronaldynamics.epfl.ch/online/Ch17.S1.html | Gerstner, Kistler, Naud, Paninski, Neuronal Dynamics, 17.1 (textbook) | 37340 | 12717 / 405 | 2 |
| dgca3-neurondynamics-ch17-s2 | https://neuronaldynamics.epfl.ch/online/Ch17.S2.html | same book, 17.2 Hopfield Model (formulas appear twice: Unicode and TeX) | 189762 | 35413 / 1133 | 2, 3 |
| dgca3-neurondynamics-ch17-s3 | https://neuronaldynamics.epfl.ch/online/Ch17.S3.html | same book, 17.3 Memory networks with spiking neurons | 84066 | 16102 / 523 | 2 |
| dgca3-neurondynamics-ch17-s4 | https://neuronaldynamics.epfl.ch/online/Ch17.S4.html | same book, 17.4 Summary | 38054 | 1307 / 50 | 3 |
| dgca3-scholarpedia-hopfield | http://www.scholarpedia.org/article/Hopfield_network | Hopfield 2007, "Hopfield network", Scholarpedia 2(5):1977; encyclopedia article; cut from "Dense Associative Memory" on (size) | 79248 | 16499 / 186 | 3 |
| dgca3-ccn-attractor | https://compcogneuro.org/attractor/ | O'Reilly et al., web edition of the CCN book, page "Attractor" (short) | 35456 | 9379 / 43 | 2, 3 |

Totals of text.txt: field 1 = 166,606 chars (three texts); field 2 = 173,740 chars without the shared chapter 7 (seven texts, of which four are the sections of one book chapter), 223,536 with it. The brief's 200 KB ceiling holds for field 2 only if chapter 7 is counted under field 1.

## Section headings with line numbers

### hippocampus-ccnbook-ed5 (chapter 7 only)
58 7.1 Episodic Memory; 128 7.1.1 Exploration of Catastrophic Interference; 132 7.2 The Hippocampus and Pattern Separation / Pattern Completion; 145 7.2.1 Hippocampal Anatomy; 201 7.2.2 Properties of Hippocampal Neurons: Sparseness, Pattern Separation; 259 7.2.3 Pattern Completion: Cued Recall; 291 7.2.4 Exploration; 296 7.3 Complementary Learning Systems; 358 7.3.1 Amnesia: Anterograde vs. Retrograde; 401 7.3.2 Memory Consolidation from Hippocampus to Neocortex; 431 7.3.3 Role of Space in the Hippocampus; 460 7.3.4 Theta Waves; 489 7.3.5 The Function of the Subiculum; 508 7.4 Familiarity and Recognition Memory; 545 7.5 Priming: Weight and Activation-Based; 587 7.5.1 Exploration; 592 7.6 Appendix; 596 7.6.1 Hippocampus Theta Phase. Lines 1-57 are the chapter introduction, unnumbered.

### hippocampus-kumaran2016
2 title; 16 Abstract; 33 Complementary Learning Systems; 61 Summary of the theory; 234 Replay of hippocampal memories and interleaved learning; 359 Challenges arising from recent empirical findings; 364 The hippocampus, inference and generalization; 444 Rapid schema-dependent consolidation; 541 Links between CLS Theory and Machine Learning Research; 576 Neural Networks and Replay; 589 Continual Learning and the Hippocampus; 621 Neural Networks with External Memory and the Hippocampus; 678 Concluding Remarks.

### hippocampus-squire2015
62 Abstract; 80 Studies of retrograde amnesia in memory-impaired patients; 110 Neuroimaging studies of normal memory; 132 Animal studies of memory consolidation; 136 Are temporal gradients of retrograde amnesia reliably observed in animals?; 160 Interpreting behavioral measures and cognitive factors; 188 Monitoring metabolic, immediate early gene, and neurophysiological signatures of consolidation at various times after training; 208 The use of molecular-genetic techniques to illuminate mechanisms of hippocampal-neocortical dialogue; 218 Conclusions. Lines 1-61 are the author block.

### dgca3-rolls2013
3 Abstract; 9 Introduction; 15 Background to the approach to hippocampal function; 17 Event and episodic memory; 23 Systems-level functions and connections of the primate hippocampus; 37 Hippocampal circuitry; 46 CA3 as an autoassociation or attractor memory: pattern completion; 48 Arbitrary associations, and pattern completion in recall; 60 Storage capacity; 74 Recall and completion; 84 Continuous, spatial, patterns and CA3 representations; 100 Perforant path inputs to CA3 cells initiate recall in CA3 and contribute to generalization; 106 The dilution of the CA3 recurrent collateral connectivity enhances memory storage capacity and pattern completion; 118 Noise and stability produced by the diluted connectivity and the graded firing rates in the CA3-CA3 attractor network; 126 Pattern separation of CA3 cell populations encoding different memories; 132 Pattern separation and the sparse connectivity of the mossy fibre inputs to CA3 cells; 146 Pattern separation and the sparseness of the firing of the dentate granule cell input via the mossy fibres to CA3 cells; 150 Pattern separation and the large number of dentate granule cells providing inputs via the mossy fibres to CA3 cells; 154 Sparseness of the CA3 cell representation and pattern separation; 158 Neurogenesis of dentate granule cells to provide new representations in CA3 uncorrelated with previous CA3 representations; 162 The direct perforant path to CA3 cell input: poor at pattern separation and forcing a new memory pattern into CA3 cell firing; 169 Pattern separation performed by dentate granule cells; 181 Tests of pattern separation and pattern completion; 185 Dentate granule cells; 189 Mossy fiber inputs to CA3 and learning; 193 Perforant path inputs to CA3 and recall; 197 CA3 and pattern completion; 211 Recall via CA1 to neocortex: a reverse hierarchy of pattern associators each performing pattern completion.

### dgca3-neurondynamics-ch17-s1 to s4
The tag stripper left "# " as the heading marker with the title on a later line; titles below are the lines that start with the number. The first ~15 lines of each file are site navigation.
s1: 18 17.1 Associations and memory; 109 17.1.1 Recall, recognition, and partial information; 210 17.1.2 Neuronal assemblies; 324 17.1.3 Working memory and delayed matching-to-sample tasks.
s2: 18 17.2 Hopfield Model; 122 17.2.1 Detour: Magnetic analogy; 269 17.2.2 Patterns in the Hopfield model; 361 17.2.3 Pattern retrieval; 656 17.2.4 Memory capacity; 841 17.2.5 The energy picture; 969 17.2.6 Retrieval of low-activity patterns.
s3: 18 17.3 Memory networks with spiking neurons; 41 17.3.1 Activity of spiking networks; 386 17.3.2 Excitatory and inhibitory neurons.
s4: 17.4 Summary (about 1 KB). The chapter's own opening page (Ch17.html, a table of contents) was dropped.

### dgca3-scholarpedia-hopfield
58 Contents; 94 Computers as dynamical systems; 106 Binary neurons; 136 Graded neuron response and continuous variables; 145 Illustration: 2 neuron flip-flop; 153 Associative memory; 169 Generalized Hopfield networks: other networks equivalent to symmetric networks; 179 Computation through optimization. Lines 1-57 are the page header and author list.

### dgca3-ccn-attractor
3 Attractor; 19 Energy and Harmony; 34 Simulations.

## What could not be had, and what was dropped
- McClelland, McNaughton, O'Reilly 1995 (Psychological Review): fetched in full from the author's page (http, 1,315,234 bytes; the https address resets the connection), but its text.txt was 297 KB, too large beside the others, so its directory was removed. Kumaran et al. 2016 is the updated statement. Refetch: http://web.stanford.edu/~jlmcc/papers/McCMcNaughtonOReilly95.pdf
- CompCogNeuro web pages compcogneuro.org/hippocampus, /episodic-memory, /stability-plasticity-dilemma: only 0.4 to 2.6 KB of text each (the rest is loaded by script); their directories were removed. The book PDF's chapter 7 replaced them. compcogneuro.org/combinatorial-vs-conjunctive was fetched and removed (outside the list).
- Europe PMC full-text XML for Squire 2015 gave HTTP 500 twice; the PMC journal page was used.
- Thin coverage by headings: field 1 items 2 (what biases replay: novelty, reward, salience; what is never consolidated) rest on Kumaran's "Replay..." section and ch. 7.3.2 alone; Squire 2015 has no section headed on sleep replay. Field 2 item 3 "spurious states" and "correlated patterns" have no heading of their own; they may sit under 17.2.4 and Rolls "Storage capacity". Not read for content.
