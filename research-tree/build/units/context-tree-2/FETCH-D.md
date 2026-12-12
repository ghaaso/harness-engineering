# FETCH-D: teaching texts for vessels- and barneshut- (helper D, 2026-12-02)

Directories under research-tree/build/teaching/context-tree/. Items are read off the headings below, not off content.

| directory | URL | what | original bytes | text.txt | items of must-cover |
|---|---|---|---|---|---|
| vessels-cvphysiology-hemodynamics | https://cvphysiology.com/hemodynamics/h001,h002,h003,h004,h005,h006,h010,h011,h013 | Klabunde, Cardiovascular Physiology Concepts, hemodynamics pages (undated site); web pages, 9 files kept as src-hNNN.html | 139,000 in all (9 files, 10-15 KB each) | 28066 chars, 140 lines | field 1: 2 (h003, h004, h005), part of 1 (h010 pressure gradients, h013 velocity vs flow) |
| vessels-wbe1997-allometric-scaling | https://www.sccs.swarthmore.edu/users/08/bblonder/phys120/docs/wbe.pdf | West, Brown, Enquist 1997, A general model for the origin of allometric scaling laws in biology, Science 276:122-126; paper (course-hosted copy); cut at References and Notes | 397,774 | 30760 chars, 352 lines | field 1: 5 (the model), none of the others by heading |
| vessels-hagmeijer-venner-murray-review | https://arxiv.org/pdf/1812.09706 | Hagmeijer, Venner 2018, Critical review of Murray's theory for optimal branching in fluidic networks; review paper (arXiv); cut at References | 252,350 | 29531 chars, 1553 lines | field 1: 3 and 4 (sections I-V: background, fully developed flows, generalisation for a single channel, for a branching) |
| vessels-baeyens-schwartz-vascular-remodeling | https://www.ebi.ac.uk/europepmc/webservices/rest/PMC4694763/fullTextXML | Baeyens, Schwartz 2016, Biomechanics of vascular mechanosensation and remodeling, Mol Biol Cell 27:7-11; tutorial review (Europe PMC XML); body only | 81,223 | 14312 chars, 23 lines | field 1: 6 (section 'shear stress set point theory') |
| barneshut-demmel-cs267-hierarchical-nbody | https://people.eecs.berkeley.edu/~demmel/cs267/lecture26/lecture26.html and .../lecture27/lecture27.html | Demmel, CS267 (UC Berkeley, 1996), Fast Hierarchical Methods for the N-body Problem, parts 1 and 2 (numbered Lecture 24 and 25 in the pages); course notes | 18,036 + 38,078 | 45148 chars, 1118 lines | field 2: 1, 2 (quadtrees/octtrees, Barnes-Hut), 4 (FMM, parallel BH/FMM) |
| barneshut-springel-saas-fee-tree-codes | https://arxiv.org/pdf/1412.5187 | Springel 2014, High performance computing and numerical modelling, Saas-Fee lecture notes; lecture notes; kept sec 2.5 and 4.4-4.5 | 2,575,333 | 16698 chars, 371 lines | field 2: 1, 2 (4.4.1-4.4.3), cost (4.4.4) |
| barneshut-dehnen-read-force-computation | https://arxiv.org/pdf/1105.1082 | Dehnen, Read 2011, N-body simulations of gravitational dynamics, Eur Phys J Plus; review; kept sec 3.5 only | 6,827,040 | 27406 chars, 386 lines | field 2: 1, 2, 4 (3.5.1 incl. FMM-type falcON), 5 (3.5.2 grid-based, 3.5.4 hybrid) |
| barneshut-warren-salmon-hashed-oct-tree | https://www.cs.umd.edu/class/fall2019/cmsc714/readings/Warren-nbody.pdf | Warren, Salmon, A Parallel Hashed Oct-Tree N-Body Algorithm (Supercomputing 1993); paper (course-hosted copy); cut at References | 1,126,583 | 42500 chars, 466 lines | field 2: 1 (3.2 tree construction), 2 (3.5 traversal), 3 (2.2 analytic error bounds) |

pdftotext without -layout (reading order) for the two-column PDFs (WBE, Hagmeijer, Warren); with -layout for Springel, Dehnen. Tools: research-tree/build/teaching/context-tree/_tools-D/ (strip.mjs, sel.mjs). Springel kept source lines 486-546 and 2269-2577 of its layout text; Dehnen lines 1132-1517.

## Headings with line numbers (text.txt)

### vessels-baeyens-schwartz-vascular-remodeling
```
1:## INTRODUCTION
5:## MECHANOTRANSDUCTION THROUGH THE JUNCTIONAL COMPLEX
9:## SENSING FLOW MAGNITUDE IN VESSEL REMODELING: THE SHEAR STRESS SET POINT THEORY
14:## SENSING FLOW FREQUENCY
18:## SENSING FLOW DIRECTION
21:## CONCLUSION AND PERSPECTIVES
```

### vessels-cvphysiology-hemodynamics
```
1:=== cvphysiology.com/hemodynamics/h001 ===
2:# Hemodynamics (Pressure, Flow, and Resistance)
17:=== cvphysiology.com/hemodynamics/h002 ===
18:# Resistance to Blood Flow
31:=== cvphysiology.com/hemodynamics/h003 ===
32:# Determinants of Resistance to Flow (Poiseuille's Equation)
49:=== cvphysiology.com/hemodynamics/h004 ===
50:# Series and Parallel Vascular Networks
68:=== cvphysiology.com/hemodynamics/h005 ===
69:# Parallel Resistance Calculations
81:=== cvphysiology.com/hemodynamics/h006 ===
82:# Laminar Flow
94:=== cvphysiology.com/hemodynamics/h010 ===
95:# Pressure Gradients
107:=== cvphysiology.com/hemodynamics/h011 ===
108:# Viscosity of Blood
122:=== cvphysiology.com/hemodynamics/h013 ===
123:# Velocity versus Flow of Moving Blood
129:## F = V · A
134:## F ∝ V · r2
```

### vessels-hagmeijer-venner-murray-review
```
8:I. BACKGROUND
80:II. FULLY DEVELOPED FLOWS
473:III. GENERALISATION OF MURRAY'S THEORY FOR A SINGLE CHANNEL
570:IV. GENERALISATION OF MURRAY'S THEORY FOR A BRANCHING
1470:V. CONCLUSIONS
```

### vessels-wbe1997-allometric-scaling
```
5:2 December 1996; accepted 10 February 1997
309:REPORTS
```

### barneshut-dehnen-read-force-computation
```
1:3.5 Force computation
12:3.5.1 Approximating direct summation
219:3.5.2 Grid-based methods
292:3.5.3 Basis function methods
371:3.5.4 Hybrid methods
```

### barneshut-demmel-cs267-hierarchical-nbody
```
3:# CS267: Lecture 24, Apr 11 1996
5:# Fast Hierarchical Methods for the N-body Problem, Part 1
7:## Table of Contents
18:## Motivation
76:## How to reduce the number of particles in the force sum
119:## Quadtrees and Octtrees
209:## The Barnes-Hut Algorithm
356:=== PART 2 ===
359:# CS267: Lecture 25, Apr 16 1996
361:# Fast Hierarchical Methods for the N-body Problem, Part 2
363:## Table of Contents
408:## The Fast Multipole Method (FMM)
412:V. Rokhlin, J. Comp. Phys. v. 60, 1985 and
437:### Potentials and Forces
508:### Multipole expansion of the potential
601:### Inner expansions, and converting among expansions
714:### The Fast Multipole Method
842:### Complexity of the Fast Multipole Method
852:## Parallelizing Barnes-Hut and the FMM
885:### Spatial Partitioning
984:### Tree Partitioning
1092:## Bibliography
```

### barneshut-springel-saas-fee-tree-codes
```
1:2.5 Calculating the dynamics of an N-body system
63:4.4 Hierarchical multipole methods ("tree codes")
70:4.4.1 Multipole expansion
157:4.4.2 Hierarchical grouping
197:4.4.3 Tree walk
229:4.4.4 Cost of the tree-based force computations
283:4.5 TreePM schemes
```

### barneshut-warren-salmon-hashed-oct-tree
```
47:1 Introduction
88:2.1 Multipole Methods
95:2.2 Analytic Error Bounds
160:3 Computational Approach
174:3.1 Key construction and the Hashing Function
271:3.2 Tree Construction
278:3.3 Parallel Data Decomposition
292:3.4 Parallel Tree Construction
303:3.5 Tree Traversal
414:4 Performance
441:5 Multi-purpose Applications
448:6 Future Improvements
452:7 Conclusion
```

WBE and Hagmeijer are reading-order text: WBE has no section headings in its body (the Science paper has none); line 309 "REPORTS" is a page header.

## Not had
- Murray 1926 (PNAS, PMC1084489) and Sherman 1981 (J Gen Physiol, PMC2228620): Europe PMC full text is "not open access" for both; PDF routes (PMC, pnas.org, rupress.org, europepmc render) gave 403 or a 1.8 KB check page. Not got round. The derivation of Murray's law is in Hagmeijer and Venner instead.
- A tier-by-tier teaching text (radius, number, total cross-section, velocity, pressure per tier): LibreTexts De Anza 7.1 and 7.2 were fetched, their page metadata marks them as OpenStax-sourced, so they were deleted. Duke, Jakoi, "Introductory Human Physiology, CV 3. Circulatory System" (https://histology.oit.duke.edu/MBS/Videos/Phys/Phys%204.4%20CV%20Pressure%20Vol%20Flow/Phys%204.4%20CV%20Pressure%20Vol%20Flow%20NOTES.pdf, 82,633 bytes, 18 KB text; names tiers and functions) was fetched but not stored, to stay at four texts; it is in the helper scratchpad d/duke.pdf and can be added. Item 1 (radius, number, cross-section per tier) rests on cvphysiology h010 and h013 and is thin.
- Item 4 measured exponents and area-preserving branching: not under any kept heading. Keelan, Hague 2020, arXiv 2007.07039 (junction exponents, 47 KB text) fetched, not stored.
- Item 5: space-filling is in WBE; equal terminal units, energy minimisation of the whole tree, impedance matching not found under headings (the WBE text uses the word impedance 5 times).
- Item 6: one short review (Baeyens, Schwartz, 14 KB); no text on the local remodelling rule in equations.
- Salmon and Warren 1994 "Skeletons from the treecode closet": no open copy found; the 1993 Warren and Salmon paper by the same authors taken instead. Salmon's 1991 Caltech thesis (thesis.library.caltech.edu/6291): download failed (connection error, twice).
- Barnes and Hut 1986 Nature: no open copy found. Barnes's treecode guide (ifa.hawaii.edu/faculty/barnes/treecode/treeguide.html): connection failed over http and https. Barnes 2026 "Treecode2" (arXiv 2602.06295, 171 KB text) fetched, not kept (size).
- Field 2 item 3 improved criteria by estimated error: only Warren and Salmon 2.2 by heading; item 4 individual time steps and rebuild against update, and item 5 depth and momentum non-conservation: no heading; Dehnen 2.3.3 (time-step choice) not kept.
- Wikipedia (Murray's law, Barnes-Hut simulation) not taken: not by the field's researchers.
