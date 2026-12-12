# FETCH-B: grid cells (field 1) and the fly mushroom body (field 2)

All texts are under research-tree/build/teaching/context-tree/<directory>/ (original `src.*`, plain text `text.txt`). Extraction tool: `_tools-B/strip.mjs` (HTML/XML tags stripped; PDFs by pdftotext). Reference lists, author blocks, acknowledgements, methods and supplements are cut from `text.txt` as stated. No wet-lab protocol is in any `text.txt` (the methods sections of Lin 2014, Litwin-Kumar 2017 and Wei 2015 are cut).

| directory | exact URL | what | bytes of original | chars / lines of text.txt | must-cover items (read off its headings) |
|---|---|---|---|---|---|
| gridcells-scholarpedia | http://www.scholarpedia.org/article/Grid_cells | Moser E, Moser M-B, "Grid cells", Scholarpedia; encyclopedia article. Figure 1 legend and body kept; "Future" section, references and page furniture cut | 56907 | 16254 / 68 | 1, 3, 4 (headings: An entorhinal spatial map; Grid cells and neural circuits for path integration; The relation between grid cells and place cells; Models of grid cell formation) |
| gridcells-moser-nobel | https://www.nobelprize.org/uploads/2018/06/edvard-moser-lecture.pdf | Moser EI 2014, "Grid cells and the entorhinal map of space", Nobel lecture; lecture. References cut | 11208659 | 58568 / 858 | 1, 3, 4, 6 (sections 3 to 8, see headings) |
| gridcells-fiete2008 | https://pmc.ncbi.nlm.nih.gov/articles/PMC6670990/ | Fiete IR, Burak Y, Brookings T 2008, "What grid cells convey about rat location", J Neurosci; paper. Abstract to end of "Downstream uses" kept; Experimental tests, Discussion, Appendix and references cut | 251841 | 61452 / 271 | 1, 2, 3, 4, 5 (headings: Capacity; Carry-free arithmetic; Narrow range of grid periods; Downstream uses: place-label readout, explicit metric readout) |
| gridcells-wei2015 | https://elifesciences.org/download/aHR0cHM6Ly9jZG4uZWxpZmVzY2llbmNlcy5vcmcvYXJ0aWNsZXMvMDgzNjIvZWxpZmUtMDgzNjItdjIueG1s/elife-08362-v2.xml | Wei X-X, Prentice J, Balasubramanian V 2015, "A principle of economy predicts the functional architecture of grid cells", eLife; paper (JATS XML). Introduction to Discussion kept; Materials and methods cut | 363562 | 59692 / 130 | 2, 5 (headings: Efficient grid coding in one dimension; Trade-off between precision and ambiguity; Optimizing two-dimensional grids; Comparison to experiment) |
| mushroombody-parnas2024 | https://eprints.whiterose.ac.uk/id/eprint/214777/1/Learn.%20Mem.-2024-Parnas-a053825.pdf | Parnas M, Manoim JE, Lin AC 2024, "Sensory encoding and memory in the mushroom body: signals, noise, and variability", Learn Mem; review (CC BY). Stands in for Modi 2020. References cut | 1748906 | 43897 / 116 | 2, 3, 5 (headings: Olfactory memory in Drosophila; Pattern separation by sparse odor coding in Kenyon cells; Development and homeostasis of sparse coding; Stimulus-specific neuromodulation; Compartmentalized neuromodulation) |
| mushroombody-lin2014 | https://pmc.ncbi.nlm.nih.gov/articles/PMC4000970/ | Lin AC, Bygrave AM, de Calignon A, Lee T, Miesenboeck G 2014, "Sparse, decorrelated odor coding in the mushroom body enhances learned odor discrimination", Nat Neurosci; paper. Summary to Discussion kept; Online methods and supplement cut | 276449 | 48317 / 140 | 2, 5 (headings: Feedback inhibition of Kenyon cell responses; Kenyon cells activate APL; APL inhibits Kenyon cells; Inhibition keeps responses sparse and distinct; learned discrimination of similar odors) |
| mushroombody-litwinkumar2017 | https://pmc.ncbi.nlm.nih.gov/articles/PMC5379477/ | Litwin-Kumar A, Harris KD, Axel R, Sompolinsky H, Abbott LF 2017, "Optimal degrees of synaptic connectivity", Neuron; paper. Summary to Discussion kept; STAR Methods cut | 339753 | 56133 / 977 | 1, 4, 5 (headings: Heterogeneous responses via random connectivity; Dimension of mixed-layer inputs and responses; Optimal connectivity under resource constraints; Classification of mixed-layer responses; Learned mixed-layer representations) |
| mushroombody-dasgupta2018 | https://pmc.ncbi.nlm.nih.gov/articles/PMC6304992/ | Dasgupta S, Sheehan TC, Stevens CF, Navlakha S 2018, "A neural data structure for novelty detection", PNAS; paper. Materials and methods cut | 201104 | 28827 / 139 | 4 (headings: Mapping Between Bloom Filters and Novelty Detection Circuits; Predicting Neural Novelty Responses; Distance- and Time-Sensitive Bloom Filters) |

Totals of `text.txt`: field 1, 196,0 K characters (four texts); field 2, 177,2 K characters (four texts). Both are under 200 KB and above the 160 KB aim.

## Section headings with line numbers (text.txt)

Headings are lines starting with `#` in the HTML/XML texts. The PDFs carry no marks, so their headings were found by pattern.

### gridcells-scholarpedia
5 Contents; 27 History; 34 Grid cells and neural circuits for path integration; 40 An entorhinal spatial map; 54 The relation between grid cells and place cells; 62 Models of grid cell formation. (Line 1 is the Figure 1 legend.)

### gridcells-moser-nobel
10 1. From psychology to neurophysiology and back; 138 2. Moving into unknown territory, the entorhinal cortex; 207 3. Grid cells and their functional organisation; 332 4. A universal map; 394 5. Grid cells and the geometry of the environment; 617 6. Fine-scale topography of the grid-cell network; 732 7. How is the grid pattern generated?; 816 8. General principles of network function.

### gridcells-fiete2008
1 Abstract; 7 Introduction; 19 Materials and Methods; 25 Representation schemes; 29 Capacity; 41 "Arithmeticity"; 51 Salient properties of grid cells; 55 Single cell; 69 Cell population, single lattice; 77 Cell population, multiple lattices; 83 Results; 87 Formal mathematical description in one dimension; 97 Capacity; 101 Capacity of idealized modular position code; 113 Capacity of grid cells; 158 Comparison with place cell coding; 164 Beyond capacity; 170 Narrow range of grid periods; 186 Carry-free arithmetic; 196 Distance metric is not preserved; 210 Robustness; 214 Downstream uses of the grid cell code; 222 Place-label readout; 250 Explicit metric readout.

### gridcells-wei2015
1 Introduction; 5 Representing place in the grid system; 16 Results; 18 The set-up; 24 Intuitions from a simplified model; 30 Efficient grid coding in one dimension; 34 Winner-take-all decoder; 41 Probabilistic decoder; 45 Trade-off between precision and ambiguity in the probabilistic decoder; 58 General grid coding in two dimensions; 62 Optimizing two-dimensional grids; 81 Comparison to experiment; 85 Comparison with experiment; 96 Discussion.

### mushroombody-parnas2024
16 Olfactory memory in Drosophila; 33 Pattern separation by sparse odor coding in Kenyon cells; 59 Development and homeostasis of sparse coding; 67 Stimulus-specific neuromodulation; 90 Compartmentalized neuromodulation locally modifies KC signaling; 92 Dendritic gain control; 95 Local inhibition; 100 Local serotonin; 103 The mushroom body in comparative perspective.

### mushroombody-lin2014
1 Summary; 5 Introduction; 13 Results; 15 Feedback inhibition of Kenyon cell responses; 37 Feedback is from all Kenyon cells to all Kenyon cells; 43 Kenyon cells activate APL; 55 APL inhibits Kenyon cells; 69 Inhibition keeps Kenyon cell responses sparse and distinct; 83 Inhibition enables learned discrimination of similar odors; 111 Partial effect of APL-specific RNAi of GABA biosynthesis; 127 Discussion.

### mushroombody-litwinkumar2017
1 Summary; 18 Introduction; 104 Results; 149 Heterogeneous responses via random connectivity; 193 Dimension of mixed-layer inputs and responses; 364 Optimal connectivity for random representations under resource constraints; 424 Heterogeneous synaptic weights; 542 Local connectivity in cerebellar cortex; 579 Classification of mixed-layer responses; 695 Learned mixed-layer representations; 781 Discussion; 796 Expansion via sparse connectivity in neural systems; 834 The cerebellar granule-cell representation; 886 Neural representations for associative learning; 943 Learning in cerebellum-like and cerebrocortical systems.

### mushroombody-dasgupta2018
1 Significance; 7 Abstract; 19 Our Contributions; 44 Results; 46 The Mapping Between Bloom Filters and Novelty Detection Circuits; 75 Predicting Neural Novelty Responses to Odor Pairs; 93 Analytically Predicting Novelty Responses; 97 Empirical Evaluation on Benchmark Datasets; 113 Building Distance- and Time-Sensitive Bloom Filters; 119 Discussion.

## Not had, and why

- Modi, Shuai, Turner 2020 (Annu Rev Neurosci): not in PubMed Central (the ID converter answers "Identifier not found in PMC"); the publisher page needs a sign-in (not bypassed). Replaced by Parnas, Manoim, Lin 2024 (open, CC BY). Items 1 and 3 (wiring randomness; output neurons, dopamine compartments, learning rule) are thinner than a full Modi review would give: Parnas treats the output stage under neuromodulation only. Aso et al. 2014, eLife (PMC4273437), which covers the output stage in full, was fetched and dropped for size (183 KB of text); it can be had again from https://pmc.ncbi.nlm.nih.gov/articles/PMC4273437/.
- Dasgupta, Stevens, Navlakha 2017: the bioRxiv URL returned a bot-check page (not bypassed). No locality-sensitive-hashing text is therefore in the set; item 4 is covered only for the Bloom-filter half (Dasgupta 2018) and the expansion and inputs-per-cell theory (Litwin-Kumar 2017). Stevens 2015, "What the fly's nose tells the fly's brain" (PMC4522789), was fetched and dropped for size; it can be had again.
- Sreenivasan and Fiete 2011 (grid cells as an error-correcting code): not in PubMed Central; no open copy found. Item 3 (error build-up) rests on the Nobel lecture sections 7 and 8, Scholarpedia, and Fiete 2008 "Carry-free arithmetic" and "Robustness".
- Moser, Rowland, Moser 2015 (PMC4315928): fetched and extracted (44 KB), then dropped to stay under 200 KB; remapping (item 4) is only in the Nobel lecture and Scholarpedia. Can be had again from https://pmc.ncbi.nlm.nih.gov/articles/PMC4315928/.
- Europe PMC full-text XML returned HTTP 500 for the PMC items; the PMC article pages were used instead (the eLife XML came from eLife).
- Scholarpedia "Grid cells" is short (about 16 KB); it does not cover the list on its own.
- Item 6 (limits, open questions) for grid cells: the Fiete Discussion and Experimental tests sections were cut for size; it rests on the Nobel lecture and the Scholarpedia "Models" section.
