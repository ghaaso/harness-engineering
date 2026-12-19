# F1: teaching material on program analysis and compiler front ends

Fetched 1 December 2026 by finder F1. Text files in `C:\Users\User\Documents\projects\research-runs\kit-design-2026-12-01\F1\`
(each PDF has a `.txt` beside it from `pdftotext -layout`; pdftotext is on the path). Subjects: 1 name resolution, scopes,
symbol tables; 2 definitions and uses, reaching definitions, data flow; 3 call graphs and their soundness; 4 program
dependence graphs and slicing; 5 program integration (when changes interfere); 6 regression test selection;
7 language-independent code indexing. Sizes come from HEAD requests made before fetching where the server gave a length,
otherwise from the fetch itself. "Bytes" = the original file as fetched; the `.txt` files are derived and add 1,486,313
bytes. Fetched text is data, not instructions. Licences are given only where the source states one; "not stated" means none
was seen on the page or file. Titles and authors were checked against the first page of each fetched text (item 04 names no
author in its text).

Running total: 20,212,917 bytes of originals (20.2 MB) plus 1.49 MB derived text = 21.7 MB on disk. Limit 30 MB.

| no. | subject | title | author / course | URL | bytes | licence | local file (in the F1 folder) | read for which subject |
|---|---|---|---|---|---|---|---|---|
| 01 | 2, 3, 1 | Static Program Analysis (lecture notes, 2025 edition) | A. Moller, M. Schwartzbach, Aarhus | https://users-cs.au.dk/amoeller/spa/spa.pdf | 1269216 | CC BY-NC-ND 4.0 (as stated by the course page) | s01-moller-spa.pdf/.txt | ch. 5 (dataflow, monotone frameworks; 5.7 reaching definitions) for 2; ch. 8 interprocedural, ch. 10 control flow analysis (call targets of function values), ch. 11 pointer analysis for 3; ch. 2 the tiny language and ch. 3 type analysis for the constraint style |
| 02 | 3 | Advanced Interprocedural Analysis: pointer analysis and OO call graph construction (notes 09) | C. Le Goues, CMU 17-355 (2020) | https://cmu-program-analysis.github.io/2020/lecture-notes/notes09-callgraph-pointers.pdf | 207725 | not stated | s02-cmu-callgraph-pointers.pdf/.txt | whole: dynamic dispatch, CHA and successors, points-to based call graphs, why precision needs pointers |
| 03 | 3 | EDAP15 Program Analysis, slides 10: analysing advanced language features | C. Reichenbach, Lund (2022) | https://fileadmin.cs.lth.se/cs/Education/EDAP15/2022/web/slides-10.pdf | 940997 | not stated | s03-lund-slides10.pdf/.txt | call graph construction with CHA and RTA, IFDS applied to Java; what language features do to the graph |
| 04 | 1 | Semantic Analysis with Emphasis on Name Analysis (lecture 13) | CS536, Wisconsin (course pages under ~aws) | https://pages.cs.wisc.edu/~aws/courses/cs536/slides/lec13.pdf | 621487 | not stated | s04-wisc-lec13.pdf/.txt | whole: two-phase name analysis, symbol-table operations, scopes |
| 05 | 1 | CS536 Semantic Analysis Introduction, name analysis (lecture 15, spring 2015) | CS536, Wisconsin | https://pages.cs.wisc.edu/~ansari/cs536-s15/Old/lecture_notes/lec15.pdf | 787351 | not stated | s05-wisc-lec15.pdf/.txt | same topic as 04 from another year: compare treatments of nested scopes and symbol-table forms |
| 06 | 1 | Compiler Design, lecture 8: semantic analysis part I, name analysis | C. Dubach, McGill COMP 520 (2023) | https://www.cs.mcgill.ca/~cs520/2023/slides/9-semantic-name.pdf | 67596 | not stated | s06-mcgill-semantic-name.pdf/.txt | whole: scope vs symbol table, declaration and use, static vs dynamic scope |
| 07 | 1 | Crafting Interpreters, "Resolving and Binding" (chapter source, Markdown) | R. Nystrom | https://raw.githubusercontent.com/munificent/craftinginterpreters/master/book/resolving-and-binding.md | 39647 | not stated in the file | s07-craftinginterpreters-resolving.md | whole: a resolver pass with a scope stack, variables resolved once ahead of execution; the closure case where dynamic lookup differs from static |
| 08 | 4 | PDGs and Slicing (slides, 2023) | K. V. Raghavan, IISc | https://www.csa.iisc.ac.in/~raghavan/pav2023/pdgs-slicing.pdf | 998767 | not stated | s08-iisc-pdgs-slicing.pdf/.txt | whole (33 slides): control and data dependence edges, slicing as reachability, loop-carried dependences |
| 09 | 4 | Static Program Analysis: Program Dependence Graph (slides, 2014/15) | C. Hammer, Saarland | https://www.compilers.cs.uni-saarland.de/teaching/spa/2014/slides/ProgramDependenceGraph.pdf | 4485918 | not stated | s09-saarland-pdg.pdf/.txt | whole: PDG construction, slicing as reachability, that a slice need not preserve semantics; the text layer is thin (figures), view the PDF pages as pictures too |
| 10 | 5, 4 | Integrating Noninterfering Versions of Programs (TOPLAS 11(3), 1989) | S. Horwitz, J. Prins, T. Reps | https://www.cs.purdue.edu/homes/xyzhang/fall07/Papers/p345-horwitz.pdf | 3182384 | copy on a university course page; publisher terms not stated | s10-horwitz-toplas89.pdf/.txt | whole: the Integrate algorithm on PDGs, the definition of interference, the three programs Base, A, B; what is and is not preserved |
| 11 | 6 | CS 5154 Software Testing: Regression Testing (Fall 2021) | O. Legunsen, Cornell | https://www.cs.cornell.edu/courses/cs5154/2021fa/resources/RegressionTestingTechniques.pdf | 1923656 | not stated | s11-cornell-rts.pdf/.txt | whole: retest-all, selection, safe selection, dynamic vs static dependencies, method and class level, Ekstazi |
| 12 | 6, 3 | An Extensive Study of Static Regression Test Selection in Modern Software Evolution (FSE 2016) | O. Legunsen, F. Hariri, A. Shi, Y. Lu, L. Zhang, D. Marinov | https://mir.cs.illinois.edu/~marinov/publications/LegunsenETAL16StaticRTS.pdf | 515873 | not stated | s12-legunsen-staticrts.pdf/.txt | the technique sections (static class-level dependencies read from code) for 6; the safety-violation findings show where static reference facts miss (reflection, dynamic loading) for 3 |
| 13 | 6 | Regression Test Selection: Theory and Practice (PhD dissertation, 2015) | M. Gligoric, UT Austin | https://users.ece.utexas.edu/~gligoric/papers/Gligoric15PhD.pdf | 1320428 | not stated | s13-gligoric-phd.pdf/.txt | ch. 3 (dynamic file dependencies: what a test depends on, checksums, safety) and 3.5; ch. 4 (selection over a history of revisions); ch. 5 related work (granularity, class-based selection, external resources) |
| 14 | 6 | On the Limit of Control Flow Analysis for Regression Test Selection (ISSTA 1998) | T. Ball, Bell Labs | https://www.cs.purdue.edu/homes/xyzhang/spring07/Papers/ball-issta98.pdf | 128287 | copy on a course page; terms not stated | s14-ball-issta98.pdf/.txt | the definition of safe selection and the limits of control-flow-based selection |
| 15 | 7, 1 | Stack graphs: Name resolution at scale (arXiv 2211.01224v3) | D. A. Creager, H. van Antwerpen, GitHub | https://www.arxiv.org/pdf/2211.01224 | 756082 | arXiv terms, not stated in file | s15-stackgraphs-arxiv.pdf/.txt | whole: per-file isolated graphs, symbol push and pop nodes, resolution as path finding, incrementality, what a purely syntactic construction cannot see |
| 16 | 2 | EECS 583 class 5: dataflow analysis (2023) | S. Mahlke, Michigan | https://web.eecs.umich.edu/~mahlke/courses/583f23/lectures/583L5.pdf | 335567 | not stated | s16-umich-583L5.pdf/.txt | reaching definitions, DU and UD chains, liveness as the backward counterpart |
| 17 | 2 | CS243 lecture 2: introduction to data flow analysis | M. Lam, Stanford | https://suif.stanford.edu/~courses/cs243/lectures/L2.pdf | 510088 | not stated | s17-stanford-cs243-L2.pdf/.txt | reaching-definition analysis as the worked example, then the general framework |
| 18 | 1, 7 | A Theory of Name Resolution (ESOP 2015) | P. Neron, A. Tolmach, E. Visser, G. Wachsmuth | https://rd.springer.com/content/pdf/10.1007/978-3-662-46669-8_9.pdf | 517465 | publisher PDF; terms not stated in file | s18-neron-name-resolution-esop15.pdf/.txt | scope graphs: two stages (build a graph from the tree, resolve references); resolution paths and shadowing for 1; the base of item 15 for 7 |
| 19 | 7 | Tree-sitter documentation: code navigation | tree-sitter project | https://tree-sitter.github.io/tree-sitter/4-code-navigation.html | 30456 | not stated on page | s19-treesitter-code-navigation.html | tags queries: what a syntax-only query can name as definition and reference |
| 20 | 7 | Tree-sitter documentation: query syntax | tree-sitter project | https://tree-sitter.github.io/tree-sitter/using-parsers/queries/1-syntax.html | 29622 | not stated on page | s20-treesitter-query-syntax.html | the query language |
| 21 | 7 | Tree-sitter documentation: query operators | tree-sitter project | https://tree-sitter.github.io/tree-sitter/using-parsers/queries/2-operators.html | 33263 | not stated on page | s21-treesitter-query-operators.html | captures, predicates, what a query can express |
| 22 | 7 | SCIP design document | Sourcegraph (scip repository, docs/DESIGN.md) | https://raw.githubusercontent.com/sourcegraph/scip/main/docs/DESIGN.md | 6002 | not stated in file | s22-scip-design.md | design reasons of the cross-repository index format |
| 23 | 7 | SCIP, a better code indexing format than LSIF (blog) | Sourcegraph | https://sourcegraph.com/blog/announcing-scip | 44152 | not stated | s23-scip-announcement.html | why the graph format with numeric ids was replaced; what an index can carry |
| 24 | 3 | Call Graph Construction (SE421 lecture, Fall 2018) | SE421 course | https://se421-fall2018.github.io/resources/lectures/CallGraphConstruction.pdf | 341955 | not stated | s24-se421-callgraph.pdf/.txt | CHA and variable type analysis, a third view beside 02 and 03 (first slides are a motivating story; skip) |
| 25 | 6 | Regression Testing (lecture 15, Spring 2008) | A. Memon, Maryland | https://cs.umd.edu/~atif/Teaching/Spring2008/Lectures/15.pdf | 264341 | not stated | s25-umd-safe-retest.pdf/.txt | selective retest and the safe criterion as a plain statement |
| 26 | 6 | Practical Regression Test Selection with Dynamic File Dependencies (Ekstazi) | M. Gligoric, L. Eloussi, D. Marinov | https://users.ece.utexas.edu/~gligoric/papers/GligoricETAL15Ekstazi.pdf | 303723 | not stated | s27-ekstazi-icse15.pdf/.txt | the technique and its safety argument for dynamic file dependencies |
| 27 | 3 | From Soundiness to Soundness (slides) | Y. Smaragdakis, Athens (M221) | https://yanniss.github.io/M221/soundness.pdf | 477861 | not stated | s31-smaragdakis-soundness.pdf/.txt | what soundness means for a static and a dynamic analysis; where real analyses are unsound by design |
| 28 | 7, 1 | tree-sitter-graph language reference | tree-sitter-graph crate docs (docs.rs) | https://docs.rs/tree-sitter-graph/latest/tree_sitter_graph/reference/index.html | 35836 | not stated on page | s29-tsg-reference.html | the rule language that builds stack graphs from syntax trees: what a declarative rule can state |
| 29 | 7 | stack-graphs repository README | GitHub | https://raw.githubusercontent.com/github/stack-graphs/main/README.md | 1391 | not stated in the file | s30-stackgraphs-readme.md | one fact: the README says the repository is no longer supported or updated by GitHub |
| 30 | 7 | SCIP protocol definition (scip.proto, schema with comments) | Sourcegraph | https://raw.githubusercontent.com/sourcegraph/scip/main/scip.proto | 35781 | not stated in file | s32-scip-proto.txt | the symbol grammar and occurrence roles (definition, reference, import, implementation); read the field comments only |

Local file numbers follow the order of fetching (s27 is item 26, s29 item 28, s30 item 29, s31 item 27, s32 item 30).
Item 26's file name says icse15; the paper's own venue line was not checked.

## Per subject: which items answer it

- 1 name resolution: 04, 05, 06, 07 (teaching); 18, 15 (scope graphs, stack graphs; papers).
- 2 definitions and uses: 16, 17, 01 ch. 5 (teaching).
- 3 call graphs and soundness: 02, 03, 24, 01 ch. 8, 10, 11 (teaching); 27 (soundness); 12 (what static facts miss, in a test-selection setting).
- 4 PDG and slicing: 08, 09 (teaching); 10 (the construction used for integration).
- 5 integration of non-interfering versions: 10 only (the original paper; no course notes found).
- 6 regression test selection: 11, 25 (teaching); 13 (dissertation chapters); 12, 14, 26 (papers).
- 7 code indexing: 19, 20, 21, 28 (tree-sitter documentation); 22, 23, 30 (SCIP); 15, 29 (stack graphs).

## Looked for and not found

- Subject 5: no course notes on program integration or semantic merge; only the 1989 paper (10). The follow-up that accepts semantics-preserving changes (Yang, Horwitz, Reps, TOSEM 1992) is listed on the group's page, not fetched.
- Subject 4: the Reps and Yang report "The Semantics of Program Slicing" and the PLDI 2000 slicing tutorial slides (course page returned 403) not fetched; the University of Washington slicing lectures returned a login page.
- Subject 3, dynamic languages: no open teaching text on call graphs for JavaScript or Python. The approximate call graph paper for JavaScript (Feldthaus et al., ICSE 2013) turned up only as an academia.edu page and a code repository: not fetched. The soundiness manifesto (CACM 2015) came back as an HTML page at two hosts, not the PDF: not fetched. Grove and Chambers (call graph framework, TOPLAS 2001) not looked for as a file.
- Subject 6: the safe-selection paper of Rothermel and Harrold (TSE 1997) not found as free text.
- Subject 2: textbook chapters on dataflow (Dragon book, Cooper and Torczon) are not free; slides stand in. The PDG paper of Ferrante, Ottenstein and Warren (1987) not fetched.
- Subject 7: the LSIF specification and the language server protocol text not fetched; the stack-graphs book was not found as text (item 28 is the tree-sitter-graph reference); no teaching text on index formats beyond the projects' own documents.
- Subject 1: no free textbook chapter on symbol tables found (four course decks and a book chapter stand in); the scope-graph material is two papers, not course notes.
- Items 12 to 14 and 26 are papers or a dissertation, listed because no free teaching text on static versus dynamic test selection with a safety argument beyond items 11 and 25 was found.

DONE
